//! `kb build`: the study site. CI uploads it as a workflow artifact and
//! publishes it to Cloudflare Pages (.github/workflows/site.yml); on this
//! machine it is opened from disk or a local server.
//!
//! kb writes mdBook sources from the repo: a home page, the roadmap (every
//! topic by zone), the package atlas, the glossary, a page per topic (its
//! notes as a path, then its README) and the topic's reviewed notes. A note
//! page drops the `# Cornell Notes` and `## Topic:` headings, takes the
//! note's title as its H1 and moves every other heading one level up, so the
//! site's steps (study.js) read Cue Column, the four parts and the Summary.
//! Then mdBook runs, and kb adds the files that make the site an installable
//! app (manifest, icons, service worker), the practice items of the Today
//! page, and audits the output: only web files, no forbidden word, no secret.
//!
//! The pages kb writes are audited before mdBook sees them too, and mdBook's
//! `{{#include}}` and the like are escaped, so a note cannot pull other repo
//! files into the site. Links that only work in the repo become their text.
//!
//! With local.toml, a note's sources link to the AUTOSAR PDF and the folder
//! of the reference package on this machine. Those links hold local paths
//! (with masked words put back), so they are taken out before the audits,
//! and such a build is for this machine only; CI has no local.toml.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde_json::{Map, Value, json};

use crate::check::{self, GLOSSARY_UNIT, HEADING_TITLE, TOPIC_PREFIX, glossary_id};
use crate::model::{ItemStatus, NoteMeta, NoteStatus, PrivacyFile, Topic};
use crate::practice::GLOSSARY_NOTE;
use crate::repo::{self, Note, Repo, TopicDir};
use crate::text::{self, Line};

/// The site folder in the repo: book.toml, theme/, static/ and sw.js.
pub const SITE_DIR: &str = "site";
/// Files copied as they are into the output: manifest, icons, scripts.
const STATIC_DIR: &str = "static";
/// The service worker's code; kb puts the version and file list in front.
const SERVICE_WORKER: &str = "sw.js";
/// Marks a folder kb wrote, so it is only ever deleted when kb wrote it.
const MARKER: &str = ".kb-build";

/// File types the output may hold. PNG only for the icons, text only for
/// the font licences, and of files without a name only `.nojekyll`.
const WEB_FILES: &[&str] = &["html", "css", "js", "json", "svg", "png", "ico", "woff", "woff2", "ttf", "otf", "eot", "webmanifest", "wasm"];

/// The Today page's folder in the output (from site/static/practice), and
/// the practice items kb build writes into it.
pub const PRACTICE_DIR: &str = "practice";
pub const QUESTIONS_FILE: &str = "questions.json";

/// The pages of their own, at the root of the site.
const ROADMAP_PAGE: &str = "roadmap";
const ATLAS_PAGE: &str = "atlas";
const GLOSSARY_PAGE: &str = "glossary";

/// The site's settings kb needs from book.toml.
struct Config {
    title: Option<String>,
    /// `<site>/<src>`: the sources kb writes.
    src: PathBuf,
    /// `<site>/<build-dir>`: mdBook's output.
    out: PathBuf,
}

/// Reads book.toml. `src` and `build-dir` must be plain folder names inside
/// the site folder, as kb empties the first and audits the second.
fn config(site: &Path) -> Result<Config, String> {
    let path = site.join("book.toml");
    let text = fs::read_to_string(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let table: toml::Table = text.parse().map_err(|error| format!("{}: {error}", path.display()))?;
    let get = |section: &str, key: &str| table.get(section).and_then(|section| section.get(key)).and_then(|value| value.as_str());
    let plain = |name: &str| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    let (src, out) = (get("book", "src").unwrap_or("src"), get("build", "build-dir").unwrap_or("book"));
    if !plain(src) || !plain(out) || src == out {
        return Err(format!("{}: book.src and build.build-dir must be two different folder names, like src and book", path.display()));
    }
    Ok(Config { title: get("book", "title").map(String::from), src: site.join(src), out: site.join(out) })
}

// ---------------------------------------------------------------- drafts

/// What a draft preview says on top of each draft note.
pub const DRAFT_NOTICE: &str = "> **Draft, not reviewed.** This note is not on the published site. \
     Read it, compare it with its sources, then set `status: reviewed`.";

/// What a draft preview adds to a draft note's title.
const DRAFT_TITLE: &str = " (draft)";

/// For a preview of the drafts (`kb build --drafts`): draft notes and draft
/// or flagged items are built as if reviewed, each marked as a draft (the
/// note's title and a notice on top, "(draft)" before an item's prompt).
/// Retired content stays out. Returns the notes and items so marked.
pub fn show_drafts(repo: &mut Repo) -> (usize, usize) {
    let (mut notes, mut items) = (0, 0);
    for topic in &mut repo.topics {
        for note in &mut topic.notes {
            if let Some(meta) = note.meta.as_mut().filter(|meta| meta.status == NoteStatus::Draft) {
                meta.status = NoteStatus::Reviewed;
                meta.title = format!("{}{DRAFT_TITLE}", meta.title);
                note.body = format!("{DRAFT_NOTICE}\n\n{}", note.body.trim_start());
                notes += 1;
            }
        }
        for item in topic.practice.iter_mut().filter_map(|doc| doc.doc.as_mut()).flat_map(|file| file.items.iter_mut()) {
            if matches!(item.status, ItemStatus::Draft | ItemStatus::Flagged) {
                item.status = ItemStatus::Reviewed;
                item.prompt = format!("*(draft)* {}", item.prompt);
                items += 1;
            }
        }
    }
    (notes, items)
}

/// The notes of a topic that go on the site (reviewed), sorted by file name.
pub fn published(topic: &TopicDir) -> Vec<(&Note, &NoteMeta)> {
    let mut notes: Vec<(&Note, &NoteMeta)> = topic
        .notes
        .iter()
        .filter_map(|note| note.meta.as_ref().filter(|meta| meta.status == NoteStatus::Reviewed).map(|meta| (note, meta)))
        .collect();
    notes.sort_by(|a, b| a.0.stem.cmp(&b.0.stem));
    notes
}

/// A note's page in the site, from the root: `<topic path>/<stem>.html`.
fn note_href(topic: &Topic, stem: &str) -> String {
    format!("{}/{stem}.html", topic.path)
}

/// A topic's page in the site, from the root.
fn topic_href(topic: &Topic) -> String {
    format!("{}/index.html", topic.path)
}

// ---------------------------------------------------------------- text helpers

/// Text shown as it is in Markdown: one line, with Markdown's marks escaped.
fn plain_text(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::with_capacity(line.len());
    for c in line.chars() {
        if matches!(c, '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '#' | '|' | '~' | '$') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// mdBook's own commands (`{{#include}}`, `{{#playground}}`...) work in any
/// chapter, even in code, and can read any file of the repo: escaped, they
/// show as text.
fn no_mdbook_commands(text: &str) -> String {
    text.replace("{{#", "\\{{#")
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Words a minute, for the reading time of a note: study reading, slower
/// than reading for pleasure.
const WORDS_A_MINUTE: usize = 180;

/// Minutes to read a note, at least one.
fn reading_minutes(body: &str) -> usize {
    let body = body.trim_start().strip_prefix(DRAFT_NOTICE).unwrap_or(body);
    text::word_count(body).div_ceil(WORDS_A_MINUTE).max(1)
}

/// A title from a planned file name: "03_toolchain_files" → "Toolchain
/// files", "07_NeoOs" → "NeoOs" (a package page keeps its name).
fn planned_title(stem: &str) -> String {
    let rest = stem.split_once('_').map_or(stem, |(_, rest)| rest);
    if rest.chars().any(|c| c.is_ascii_uppercase()) {
        return rest.to_string();
    }
    let words: Vec<String> = rest
        .split('_')
        .filter(|word| !word.is_empty())
        .enumerate()
        .map(|(index, word)| {
            if ACRONYMS.contains(&word) {
                word.to_ascii_uppercase()
            } else if index == 0 {
                let mut chars = word.chars();
                chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
            } else {
                word.to_string()
            }
        })
        .collect();
    words.join(" ")
}

/// Words a planned note's title keeps in upper case, as the foundation
/// generator does ("05_bsw_scheduler" → "BSW scheduler"). Each is one word of
/// a stem: a stem has no slash, so "SOME/IP" cannot be one.
const ACRONYMS: &[&str] = &[
    "a2l", "adc", "api", "arxml", "asil", "bsw", "can", "cdd", "crc", "dcm", "dem", "det", "dma", "dsp", "e2e", "ecu", "elf", "fim", "gcc",
    "gpio", "hex", "hsm", "i2c", "ioc", "isr", "jtag", "lin", "llvm", "mcal", "ml", "mpu", "nvm", "nvram", "obd", "os", "pdu", "pid",
    "pll", "pwm", "rtc", "rte", "spi", "srs", "swc", "swd", "sws", "uart", "uds", "vfb", "wcet", "xcp",
];

// ---------------------------------------------------------------- links and headings

static REFERENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ {0,3}\[[^\]]+\]:\s*<?([^\s>]*)").unwrap());
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(!?)\[([^\]]*)\]\(\s*<?([^)\s>]*)>?(?:\s+"[^"]*")?\s*\)"#).unwrap());

/// What a page's links may lead to on the site: `prefix` is the folder of
/// the notes as seen from the page (`01_learning/` from a topic's README,
/// nothing from a note, which sits beside them), `stems` the published
/// notes of the topic, `assets` the files of its `01_learning/assets/`.
/// `drafts` are the topic's draft notes on the draft preview, when the site
/// has one (`KB_DRAFTS_URL`): links to them go there.
struct Links<'a> {
    prefix: &'a str,
    stems: &'a [&'a str],
    assets: &'a [String],
    drafts: Option<Drafts<'a>>,
}

/// A topic's draft notes on the draft preview: `base` is the topic's folder
/// there (`https://drafts.example.pages.dev/<topic path>`).
#[derive(Clone, Copy)]
struct Drafts<'a> {
    base: &'a str,
    stems: &'a [&'a str],
}

impl Drafts<'_> {
    /// The page of a draft note on the preview, if `stem` is one.
    fn page(&self, stem: &str, anchor: Option<&str>) -> Option<String> {
        self.stems.contains(&stem).then(|| match anchor {
            Some(anchor) => format!("{}/{stem}.html#{anchor}", self.base),
            None => format!("{}/{stem}.html", self.base),
        })
    }
}

/// The draft preview's address, from `KB_DRAFTS_URL` (CI sets it for the
/// site without drafts): an https address with nothing a link could break on.
pub fn drafts_url() -> Option<String> {
    let url = std::env::var("KB_DRAFTS_URL").ok()?;
    let url = url.trim().trim_end_matches('/');
    let fine =
        url.starts_with("https://") && url.len() > "https://".len() && !url.contains(|c: char| c.is_whitespace() || "\"'<>()`".contains(c));
    fine.then(|| url.to_string())
}

/// Where a link of a page goes on the site, or None when it only works in
/// the repo. Web pages and anchors stay; so do a published note of the same
/// topic and an image of its `assets/`, written as the site has them (the
/// images are copied beside the note pages). A draft note goes to its page
/// on the draft preview, when there is one.
fn site_target(target: &str, links: &Links) -> Option<String> {
    if target.starts_with("https://") || target.starts_with("http://") || target.starts_with('#') {
        return Some(target.to_string());
    }
    let (file, anchor) = target.split_once('#').map_or((target, None), |(file, anchor)| (file, Some(anchor)));
    let file = file.strip_prefix("./").unwrap_or(file).strip_prefix(links.prefix)?;
    if let Some(name) = file.strip_prefix(&format!("{}/", repo::ASSETS_DIR)) {
        return links.assets.iter().any(|asset| asset == name).then(|| format!("{}/{name}", repo::ASSETS_DIR));
    }
    let stem = file.strip_suffix(".md")?;
    if links.stems.contains(&stem) {
        return Some(match anchor {
            Some(anchor) => format!("{stem}.md#{anchor}"),
            None => format!("{stem}.md"),
        });
    }
    links.drafts.and_then(|drafts| drafts.page(stem, anchor))
}

/// The link of a code span that names a note, such as `01_learning/03_adc.md`
/// in a topic's list of notes: where it goes on the site, or None for other
/// code and for a note not on the site (a planned one).
fn code_link(code: &str, links: &Links) -> Option<String> {
    let path = code.trim();
    let names_note = !path.is_empty() && !path.contains(char::is_whitespace) && (path.ends_with(".md") || path.contains(".md#"));
    if !names_note || path.starts_with("http") || path.starts_with('#') {
        return None;
    }
    site_target(path, links)
}

/// A GitHub alert: `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`
/// or `> [!CAUTION]` alone on the first line of a block quote.
static CALLOUT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^ {0,3}>\s*\[!(note|tip|important|warning|caution)\]\s*$").unwrap());
static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ {0,3}> ?(.*)$").unwrap());

/// GitHub alerts as the site shows them: a `div.kb-callout` with its kind
/// as a class and a title, and the quote's lines inside, still Markdown
/// (blank lines around them, so Markdown reads them). GitHub shows the
/// same alert in the repo; mdBook's own rendering of alerts is not relied
/// on. Code is left alone.
fn callouts(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let kinds = text::markdown_lines(body);
    let mut out = String::new();
    let mut index = 0;
    while index < lines.len() {
        let caps = (kinds[index] != Line::Code).then(|| CALLOUT.captures(lines[index])).flatten();
        let Some(caps) = caps else {
            out.push_str(lines[index]);
            out.push('\n');
            index += 1;
            continue;
        };
        let kind = caps[1].to_lowercase();
        let title = format!("{}{}", kind[..1].to_uppercase(), &kind[1..]);
        out.push_str(&format!("<div class=\"kb-callout kb-callout-{kind}\">\n<p class=\"kb-callout-title\">{title}</p>\n\n"));
        index += 1;
        while let Some(inner) = lines.get(index).and_then(|line| QUOTED.captures(line)) {
            out.push_str(&inner[1]);
            out.push('\n');
            index += 1;
        }
        out.push_str("\n</div>\n");
    }
    out
}

/// A page of the repo as a page of the site. GitHub alerts become callouts.
/// Links that only work in the repo (to resources, other folders, files)
/// become their text, and reference definitions to them are dropped; code
/// is left alone. With `promote`, the note's `# Cornell Notes` and
/// `## Topic:` headings are dropped, with the blank lines after them, and
/// every other heading moves one level up. `<details>` blocks pass as they
/// are: mdBook shows HTML.
fn site_body(body: &str, links: &Links, promote: bool) -> String {
    let body = callouts(body);
    let mut out = String::new();
    let mut after_dropped = false;
    for (raw, line) in body.lines().zip(text::markdown_lines(&body)) {
        if after_dropped && line != Line::Code && raw.trim().is_empty() {
            continue;
        }
        after_dropped = false;
        match line {
            Line::Code => out.push_str(raw),
            Line::Heading(1, title) if promote && title == HEADING_TITLE => {
                after_dropped = true;
                continue;
            }
            Line::Heading(2, title) if promote && title.starts_with(TOPIC_PREFIX) => {
                after_dropped = true;
                continue;
            }
            Line::Heading(level, title) if promote && level > 1 => {
                out.push_str(&"#".repeat(level - 1));
                out.push(' ');
                out.push_str(&site_links(title, links));
            }
            _ => {
                if let Some(caps) = REFERENCE.captures(raw)
                    && site_target(&caps[1], links).is_none()
                {
                    continue;
                }
                out.push_str(&site_links(raw, links));
            }
        }
        out.push('\n');
    }
    out
}

/// A code span of a line while its links are matched: `\u{E000}<index>\u{E001}`.
static CODE_MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new("\u{E000}([0-9]+)\u{E001}").unwrap());
/// A link, or a code span outside one (links are matched first, from the left).
static LINK_OR_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("{}|{}", LINK.as_str(), CODE_MARK.as_str())).unwrap());

/// The links of one line; code spans are left alone, but a link's text may
/// be one, and a code span that names a note on the site becomes a link to
/// it. Text after an unclosed backquote counts as code, as before.
fn site_links(line: &str, links: &Links) -> String {
    // The code spans, each with its backquotes, and the line with marks for them.
    let mut code: Vec<&str> = Vec::new();
    let mut masked = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('`') {
        masked.push_str(&rest[..open]);
        let end = rest[open + 1..].find('`').map_or(rest.len(), |close| open + close + 2);
        masked.push_str(&format!("\u{E000}{}\u{E001}", code.len()));
        code.push(&rest[open..end]);
        rest = &rest[end..];
    }
    masked.push_str(rest);
    let linked = LINK_OR_CODE.replace_all(&masked, |caps: &Captures| {
        let Some(target) = caps.get(3) else {
            let span = code[caps[4].parse::<usize>().unwrap_or_default()];
            let inner = span.strip_prefix('`').and_then(|span| span.strip_suffix('`'));
            return match inner.and_then(|inner| code_link(inner, links)) {
                Some(href) => format!("[{span}]({href})"),
                None => caps[0].to_string(),
            };
        };
        match site_target(target.as_str(), links) {
            Some(href) if href == target.as_str() => caps[0].to_string(),
            Some(href) => format!("{}[{}]({href})", &caps[1], &caps[2]),
            None => caps[2].to_string(),
        }
    });
    CODE_MARK.replace_all(&linked, |caps: &Captures| code[caps[1].parse::<usize>().unwrap_or_default()].to_string()).into_owned()
}

/// The files of a topic's `01_learning/assets/`, by name.
fn asset_names(repo: &Repo, topic: &Topic) -> Vec<String> {
    let dir = repo.root.join(&topic.path).join(repo::LEARNING_DIR).join(repo::ASSETS_DIR);
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

/// An image of `assets/` in a page: Markdown `](assets/…` or HTML `src="assets/…`.
static ASSET_REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:\]\(\s*<?|\bsrc\s*=\s*")(?:\./)?assets/([A-Za-z0-9._-]+)"#).unwrap());

/// The images the pages show, as (path inside src/, file in the repo):
/// each topic's images that its pages name, beside its pages. Images no
/// published page names stay out.
pub fn assets(repo: &Repo, files: &[(String, String)]) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for topic in &repo.topics {
        let names = asset_names(repo, &topic.meta);
        let folder = format!("{}/", topic.meta.path);
        for (path, text) in files {
            let Some(page) = path.strip_prefix(&folder) else { continue };
            if page.contains('/') {
                continue;
            }
            for caps in ASSET_REF.captures_iter(text) {
                let name = &caps[1];
                let target = format!("{}{}/{name}", folder, repo::ASSETS_DIR);
                if names.iter().any(|known| known == name) && !out.iter().any(|(path, _): &(String, PathBuf)| *path == target) {
                    let from = repo.root.join(&topic.meta.path).join(repo::LEARNING_DIR).join(repo::ASSETS_DIR).join(name);
                    out.push((target, from));
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- local sources

/// Links from a note's sources to this machine (local.toml): the AUTOSAR
/// PDF and the folder of the reference package.
struct Local {
    specs: Option<PathBuf>,
    code: Option<PathBuf>,
    /// privacy.toml, for its masks and Neo names.
    privacy: PrivacyFile,
}

/// A link kb adds from local.toml; taken out before the audits.
static LOCAL_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a class="kb-local" href="[^"]*">"#).unwrap());
const LOCAL_LINK_SAFE: &str = "<a class=\"kb-local\">";

impl Local {
    fn new(repo: &Repo) -> Local {
        let paths = repo.local.as_ref().map(|local| &local.paths);
        let dir = |value: Option<&String>| value.map(PathBuf::from).filter(|path| path.is_dir());
        Local {
            specs: dir(paths.and_then(|paths| paths.autosar_specs.as_ref())),
            code: dir(paths.and_then(|paths| paths.reference_package.as_ref())),
            privacy: repo.privacy.clone(),
        }
    }

    /// The PDF of a document, anywhere under its release folder.
    fn spec(&self, release: &str, document: &str) -> Option<String> {
        let dir = self.specs.as_ref()?.join(release);
        let names = [format!("AUTOSAR_{document}.pdf"), format!("AUTOSAR_CP_{document}.pdf")];
        find_file(&dir, &names).map(|path| format!("file:///{}", url_path(&path)))
    }

    /// A path of the reference package, with the Neo names and masked words put back.
    fn code(&self, path: &str) -> Option<String> {
        let root = self.code.as_ref()?;
        self.privacy
            .real_candidates(path)
            .iter()
            .map(|candidate| root.join(candidate))
            .find(|path| path.exists())
            .map(|path| format!("vscode://file/{}", url_path(&path)))
    }
}

/// The first file with one of these names under `dir`, in any subfolder.
fn find_file(dir: &Path, names: &[String]) -> Option<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir).ok()?.filter_map(Result::ok).map(|entry| entry.path()).collect();
    entries.sort();
    for path in &entries {
        if path.is_file() && path.file_name().is_some_and(|name| names.iter().any(|wanted| name == wanted.as_str())) {
            return Some(path.clone());
        }
    }
    entries.iter().filter(|path| path.is_dir()).find_map(|path| find_file(path, names))
}

/// A path as the path of a URL: `/` between folders, other characters than
/// letters, digits and `/:._-~` percent-encoded.
fn url_path(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::new();
    for byte in text.trim_start_matches('/').bytes() {
        if byte.is_ascii_alphanumeric() || b"/:._-~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

// ---------------------------------------------------------------- pages

/// A note's place on its topic's path (the topic page): its number (from
/// its file name, else its place), title, practice items and reading time,
/// and a tag when it is a draft. study.js adds the progress on the device.
fn path_node(topic: &TopicDir, note: &Note, meta: &NoteMeta, index: usize) -> String {
    let draft = note.body.trim_start().starts_with(DRAFT_NOTICE);
    let title = if draft { meta.title.strip_suffix(DRAFT_TITLE).unwrap_or(&meta.title) } else { &meta.title };
    let digits: String = note.stem.chars().take_while(char::is_ascii_digit).collect();
    let number = if digits.is_empty() { format!("{:02}", index + 1) } else { digits };
    let items = reviewed_items(topic, &meta.id);
    let mut facts = Vec::new();
    if items > 0 {
        facts.push(plural(items, "item", "items"));
    }
    facts.push(format!("~{}′ read", reading_minutes(&note.body)));
    let tag = if draft { "<span class=\"kb-tag\">draft</span>" } else { "" };
    format!(
        "<li class=\"kb-node\" data-note=\"{}\" data-items=\"{items}\"><a href=\"{}.html\"><span class=\"kb-num\">{}</span>\
         <span class=\"kb-body\"><span class=\"kb-title\">{}</span><span class=\"kb-meta\">{}{tag}</span></span></a></li>\n",
        escape_html(&meta.id),
        escape_html(&note.stem),
        escape_html(&number),
        escape_html(title),
        facts.join(" · "),
    )
}

/// The reviewed items of a note.
fn reviewed_items(topic: &TopicDir, note: &str) -> usize {
    topic
        .practice
        .iter()
        .filter_map(|doc| doc.doc.as_ref())
        .filter(|file| file.note == note)
        .flat_map(|file| &file.items)
        .filter(|item| item.status == ItemStatus::Reviewed)
        .count()
}

/// The topics directly inside a topic.
fn subtopics<'a>(repo: &'a Repo, topic: &Topic) -> Vec<&'a TopicDir> {
    let mut found: Vec<&TopicDir> = repo.topics.iter().filter(|other| repo::parent_of(&other.meta.path) == topic.path).collect();
    found.sort_by(|a, b| a.meta.path.cmp(&b.meta.path));
    found
}

/// A topic's page: its title, the box study.js fills, its notes as a path,
/// the planned notes not on the site yet, the topics inside it, then its
/// README without its title. A planned note that is a draft links to its
/// page on the draft preview, when the site has one.
fn topic_page(repo: &Repo, topic: &TopicDir, notes: &[(&Note, &NoteMeta)], drafts: Option<Drafts>) -> String {
    let meta = &topic.meta;
    let mut page = format!("# {}\n\n", plain_text(&meta.title));
    page.push_str(&format!("<div class=\"kb-course\" data-unit=\"{}\"></div>\n\n", escape_html(&meta.id)));
    if !notes.is_empty() {
        // One HTML block: no blank line in it, or Markdown would end it.
        let nodes: String = notes.iter().enumerate().map(|(index, (note, note_meta))| path_node(topic, note, note_meta, index)).collect();
        page.push_str(&format!("<ol class=\"kb-path\">\n{nodes}</ol>\n\n"));
    }
    let stems: Vec<&str> = notes.iter().map(|(note, _)| note.stem.as_str()).collect();
    // The planned notes not on the site, and with a draft preview every draft
    // note too (a draft need not be listed as planned), in file order.
    let mut planned: Vec<&str> = meta.planned.iter().map(String::as_str).filter(|stem| !stems.contains(stem)).collect();
    for stem in drafts.map_or(&[][..], |drafts| drafts.stems) {
        if !stems.contains(stem) && !planned.contains(stem) {
            planned.push(*stem);
        }
    }
    planned.sort_unstable();
    if !planned.is_empty() {
        let items: String = planned
            .iter()
            .map(|stem| {
                let number: String = stem.chars().take_while(char::is_ascii_digit).collect();
                // A note that has a file (a draft) has its own title.
                let own = topic.notes.iter().find(|note| note.stem == *stem).and_then(|note| note.meta.as_ref());
                let title = own.map_or_else(|| planned_title(stem), |meta| plain_text(&meta.title));
                let (number, title) = (escape_html(&number), escape_html(&title));
                match drafts.and_then(|drafts| drafts.page(stem, None)) {
                    Some(href) => format!(
                        "<li class=\"kb-draft\"><span class=\"kb-num\">{number}</span><a class=\"kb-planned-title\" href=\"{}\">{title}</a></li>\n",
                        escape_html(&href)
                    ),
                    None => format!("<li><span class=\"kb-num\">{number}</span><span class=\"kb-planned-title\">{title}</span></li>\n"),
                }
            })
            .collect();
        page.push_str(&format!("<ul class=\"kb-planned\">\n{items}</ul>\n\n"));
    }
    let inside = subtopics(repo, meta);
    if !inside.is_empty() {
        let prefix = format!("{}/", meta.path);
        let links: Vec<String> = inside
            .iter()
            .map(|sub| {
                let rel = sub.meta.path.strip_prefix(&prefix).unwrap_or(&sub.meta.path);
                format!("[{}]({rel}/index.md)", plain_text(&sub.meta.title))
            })
            .collect();
        page.push_str(&format!("**Topics inside:** {}\n\n", links.join(" · ")));
    }
    let readme = format!("{}/{}", meta.path, repo::README_FILE);
    if let Some(text) = repo::read_if_text(&repo.root, &readme) {
        let text = text.replace("\r\n", "\n");
        // Its title is the page's.
        let body = match text.trim_start().strip_prefix("# ") {
            Some(rest) => rest.split_once('\n').map_or("", |(_, body)| body),
            None => text.as_str(),
        };
        let prefix = format!("{}/", repo::LEARNING_DIR);
        let assets = asset_names(repo, meta);
        page.push_str(&site_body(body.trim(), &Links { prefix: &prefix, stems: &stems, assets: &assets, drafts }, false));
    }
    page
}

/// A note's sources, for the line at the end of its page.
fn source_list(meta: &NoteMeta, local: &Local) -> Vec<String> {
    let link = |text: String, href: Option<String>| match href {
        Some(href) => format!("<a class=\"kb-local\" href=\"{}\">{}</a>", escape_html(&href), escape_html(&text)),
        None => escape_html(&text),
    };
    let mut sources = Vec::new();
    for spec in &meta.sources.spec {
        let mut text = format!("AUTOSAR {} {}", spec.release, spec.document);
        if let Some(section) = &spec.section {
            text.push_str(&format!(" §{section}"));
        }
        sources.push(link(text, local.spec(&spec.release, &spec.document)));
    }
    for code in &meta.sources.code {
        let mut text = format!("reference package {}", code.path);
        if !code.symbols.is_empty() {
            text.push_str(&format!(" ({})", code.symbols.join(", ")));
        }
        sources.push(link(text, local.code(&code.path)));
    }
    for reference in &meta.sources.refs {
        let mut text = reference.title.clone();
        if let Some(section) = &reference.section {
            text.push_str(&format!(" §{section}"));
        }
        sources.push(match &reference.url {
            Some(url) => format!("<a href=\"{}\">{}</a>", escape_html(url), escape_html(&text)),
            None => escape_html(&text),
        });
    }
    sources.dedup();
    sources
}

/// A note as a page: its title, its body with the headings moved up, and
/// its sources, with the note's id and topic for study.js.
fn note_page(topic: &Topic, meta: &NoteMeta, body: &str, links: &Links, local: &Local) -> String {
    let mut page = format!("# {}\n\n{}\n", plain_text(&meta.title), site_body(body.trim(), links, true).trim_end());
    page.push_str(&format!(
        "\n---\n\n<p class=\"kb-sources\" data-note=\"{}\" data-unit=\"{}\">Sources: {}</p>\n",
        escape_html(&meta.id),
        escape_html(&topic.id),
        source_list(meta, local).join("; ")
    ));
    page
}

/// The nearest folder above a topic, past the topics it sits in: the
/// group it is shown in on the roadmap.
fn group_of<'a>(repo: &'a Repo, topic: &Topic) -> Option<&'a str> {
    let roadmap = repo.roadmap.as_ref()?;
    let mut path = repo::parent_of(&topic.path);
    while !path.is_empty() {
        if let Some(folder) = roadmap.folders.iter().find(|folder| folder.path == path) {
            return Some(&folder.title);
        }
        path = repo::parent_of(path);
    }
    None
}

/// The roadmap: a box per zone, in it a box per group, in it a chip per
/// topic, coloured by priority (kb.css), with its count of notes.
fn roadmap_page(repo: &Repo) -> String {
    let mut page = String::from(
        "# Roadmap\n\nEvery topic of the roadmap, by zone and group. 🟨 required · 🟧 recommended · ⬜ optional · \
         🔗 linked to the reference package · ✚ added to the original roadmap. A number counts the notes on the site; \
         a ✓ marks a topic started on this device.\n\n<div class=\"kb-roadmap\">\n",
    );
    let Some(roadmap) = &repo.roadmap else { return page + "</div>\n" };
    let mut topics: Vec<&TopicDir> = repo.topics.iter().collect();
    topics.sort_by(|a, b| a.meta.path.cmp(&b.meta.path));
    let topic_paths: Vec<&str> = repo.topics.iter().map(|topic| topic.meta.path.as_str()).collect();
    for zone in &roadmap.zones {
        let mut groups: Vec<(&str, String)> = Vec::new();
        for topic in topics.iter().filter(|topic| topic.meta.zone == zone.id) {
            let meta = &topic.meta;
            let group = group_of(repo, meta).unwrap_or(&zone.title);
            let mut classes = format!("kb-chip kb-{}", meta.priority.name());
            if meta.link {
                classes.push_str(" kb-linked");
            }
            if meta.added {
                classes.push_str(" kb-added");
            }
            if topic_paths.contains(&repo::parent_of(&meta.path)) {
                classes.push_str(" kb-nested");
            }
            let notes = published(topic).len();
            let count = if notes > 0 { format!("<span class=\"kb-chip-notes\">{notes}</span>") } else { String::new() };
            let chip = format!(
                "<a class=\"{classes}\" data-topic=\"{}\" href=\"{}\">{}{count}</a>\n",
                escape_html(&meta.id),
                escape_html(&topic_href(meta)),
                escape_html(&meta.title)
            );
            match groups.iter_mut().find(|(title, _)| *title == group) {
                Some((_, chips)) => chips.push_str(&chip),
                None => groups.push((group, chip)),
            }
        }
        if groups.is_empty() {
            continue;
        }
        page.push_str(&format!(
            "<section class=\"kb-zone\" data-zone=\"{}\">\n<div class=\"kb-zone-title\">{}</div>\n<div class=\"kb-groups\">\n",
            escape_html(&zone.id),
            escape_html(&zone.title)
        ));
        for (title, chips) in groups {
            // A group named like its zone (topics right under the area) shows no title of its own.
            let heading = if title.eq_ignore_ascii_case(&zone.title) {
                String::new()
            } else {
                format!("<div class=\"kb-group-title\">{}</div>", escape_html(title))
            };
            page.push_str(&format!("<div class=\"kb-group\">{heading}<div class=\"kb-chips\">\n{chips}</div></div>\n"));
        }
        page.push_str("</div>\n</section>\n");
    }
    page.push_str("</div>\n");
    page
}

/// The package atlas: per cluster, a table of its packages, with their
/// page when it is on the site and the counts of kb scan.
fn atlas_page(repo: &Repo) -> String {
    let mut page = String::from(
        "# Package atlas\n\nThe packages of the reference package, by cluster: what each one is, the AUTOSAR modules it \
         maps to, and its files and module folders (counted by `kb scan`). A masked name has `Cust` in place of a \
         customer word.\n",
    );
    let Some(architecture) = &repo.architecture else { return page };
    let mut clusters: Vec<_> = architecture.clusters.iter().collect();
    clusters.sort_by_key(|cluster| cluster.id);
    for cluster in clusters {
        let layer = cluster.layer.name().replace('-', " ");
        page.push_str(&format!("\n## {}. {}\n\n", cluster.id, plain_text(&cluster.title)));
        let atlas = repo.topics.iter().find(|topic| topic.meta.path == cluster.atlas);
        match atlas {
            Some(topic) => page.push_str(&format!("*{layer} layer* · [the cluster's topic]({}/index.md)\n\n", topic.meta.path)),
            None => page.push_str(&format!("*{layer} layer*\n\n")),
        }
        let pages: Vec<&str> =
            atlas.map(|topic| published(topic).into_iter().map(|(note, _)| note.path.as_str()).collect()).unwrap_or_default();
        page.push_str(
            "<table class=\"kb-atlas\">\n<thead><tr><th>Package</th><th>What it is</th><th>AUTOSAR</th><th>Files</th>\
             <th>Modules</th></tr></thead>\n<tbody>\n",
        );
        for package in architecture.packages.iter().filter(|package| package.cluster == cluster.id) {
            let name = escape_html(&package.name);
            let name = match atlas {
                Some(topic) if pages.contains(&package.page.as_str()) => {
                    let stem = package.page.rsplit('/').next().unwrap_or_default().trim_end_matches(".md");
                    format!("<a href=\"{}\">{name}</a>", escape_html(&note_href(&topic.meta, stem)))
                }
                _ => name,
            };
            let files = match &package.files {
                Some(files) => {
                    let detail: Vec<String> = files.iter().map(|(kind, count)| format!("{kind} {count}")).collect();
                    format!("<span title=\"{}\">{}</span>", escape_html(&detail.join(" · ")), files.values().sum::<u32>())
                }
                None => String::new(),
            };
            page.push_str(&format!(
                "<tr><td>{name}</td><td><b>{}</b>: {}</td><td>{}</td><td>{files}</td><td>{}</td></tr>\n",
                escape_html(&package.title),
                escape_html(&package.purpose),
                escape_html(&package.autosar.join(", ")),
                package.modules.map(|modules| modules.to_string()).unwrap_or_default()
            ));
        }
        page.push_str("</tbody>\n</table>\n");
    }
    page
}

/// The glossary: every term, sorted, with its topic. Each term is a card
/// of the Today page too.
fn glossary_page(repo: &Repo) -> String {
    let mut page = String::from(
        "# Glossary\n\nAbbreviations and terms, each with what it stands for and a short explanation. Every term is \
         also a flashcard on the [Today page](practice/index.html).\n\n",
    );
    let mut terms: Vec<_> = repo.glossary.iter().flat_map(|glossary| &glossary.terms).collect();
    terms.sort_by_key(|term| (term.abbr.to_lowercase(), term.abbr.clone()));
    page.push_str(
        "<table class=\"kb-glossary\">\n<thead><tr><th>Term</th><th>Stands for</th><th>In short</th><th>Topic</th></tr></thead>\n<tbody>\n",
    );
    for term in terms {
        let topic = match repo.topic(&term.topic) {
            Some(topic) => format!("<a href=\"{}\">{}</a>", escape_html(&topic_href(&topic.meta)), escape_html(&topic.meta.title)),
            None => String::new(),
        };
        page.push_str(&format!(
            "<tr id=\"{}\"><td><b>{}</b></td><td>{}</td><td>{}</td><td>{topic}</td></tr>\n",
            escape_html(&text::kebab(&term.abbr)),
            escape_html(&term.abbr),
            escape_html(&term.meaning),
            escape_html(&term.explain)
        ));
    }
    page.push_str("</tbody>\n</table>\n");
    page
}

/// The home page: what the site is, its main pages, counts, and the topics
/// that have notes.
fn home_page(repo: &Repo, title: &str, drafts_url: Option<&str>) -> String {
    let notes: usize = repo.topics.iter().map(|topic| published(topic).len()).sum();
    // The notes' practice items and the glossary's cards, counted apart.
    let questions = questions_json(repo);
    let (cards, items): (Vec<&Value>, Vec<&Value>) =
        questions["items"].as_array().map(|items| items.iter().partition(|item| item["unit"] == GLOSSARY_UNIT)).unwrap_or_default();
    let (items, cards) = (items.len(), cards.len());
    let packages = repo.architecture.as_ref().map_or(0, |architecture| architecture.packages.len());
    let mut page = format!(
        "# {}\n\nNotes on embedded software and on the AUTOSAR architecture of the reference package. Each note opens \
         with its cue questions: answer them yourself before reading on. The Today page plans the day's practice from \
         what this device remembers.\n\n",
        plain_text(title)
    );
    // The draft notes are on the draft preview, not here.
    let drafts = drafts_url.map_or(String::new(), |url| format!("<a href=\"{}/\">Draft notes</a>", escape_html(url)));
    page.push_str(&format!(
        "<div class=\"kb-home-links\"><a href=\"practice/index.html\">Today's practice</a><a href=\"roadmap.html\">Roadmap</a>\
         <a href=\"atlas.html\">Package atlas</a><a href=\"glossary.html\">Glossary</a>{drafts}</div>\n\n",
    ));
    let stat = |count: usize, label: &str| format!("<div><b>{count}</b><span>{label}</span></div>");
    page.push_str(&format!(
        "<div class=\"kb-stats\">{}{}{}{}{}</div>\n",
        stat(repo.topics.len(), "topics"),
        stat(notes, "notes"),
        stat(items, "practice items"),
        stat(cards, "glossary cards"),
        stat(packages, "packages")
    ));
    let with_notes: Vec<(&TopicDir, usize)> =
        repo.topics.iter().map(|topic| (topic, published(topic).len())).filter(|(_, notes)| *notes > 0).collect();
    if !with_notes.is_empty() {
        page.push_str("\n## Topics with notes\n\n");
        for (topic, notes) in with_notes {
            page.push_str(&format!(
                "- [{}]({}/index.md): {}\n",
                plain_text(&topic.meta.title),
                topic.meta.path,
                plural(notes, "note", "notes")
            ));
        }
    }
    page
}

/// The menu: the site's own pages, then per area its folders (as titles
/// that are no page), topics and notes, nested as in the repo.
fn summary(repo: &Repo) -> String {
    let mut summary = format!(
        "# Summary\n\n[Home](README.md)\n[Roadmap]({ROADMAP_PAGE}.md)\n[Package atlas]({ATLAS_PAGE}.md)\n[Glossary]({GLOSSARY_PAGE}.md)\n"
    );
    let Some(roadmap) = &repo.roadmap else { return summary };
    let mut areas: Vec<_> = roadmap.folders.iter().filter(|folder| !folder.path.contains('/')).collect();
    areas.sort_by(|a, b| a.path.cmp(&b.path));
    for area in areas {
        let mut lines = Vec::new();
        menu(repo, &area.path, 0, &mut lines);
        if !lines.is_empty() {
            summary.push_str(&format!("\n# {}\n\n{}\n", plain_text(&area.title), lines.join("\n")));
        }
    }
    summary
}

/// The menu lines of what is inside `parent`: folders are draft chapters
/// (a title, no page); topics link their page, then their notes and the
/// topics inside them.
fn menu(repo: &Repo, parent: &str, depth: usize, lines: &mut Vec<String>) {
    let Some(roadmap) = &repo.roadmap else { return };
    let indent = "    ".repeat(depth);
    let mut children: Vec<(&str, Option<&TopicDir>, &str)> = roadmap
        .folders
        .iter()
        .filter(|folder| repo::parent_of(&folder.path) == parent)
        .map(|folder| (folder.path.as_str(), None, folder.title.as_str()))
        .chain(
            repo.topics
                .iter()
                .filter(|topic| repo::parent_of(&topic.meta.path) == parent)
                .map(|topic| (topic.meta.path.as_str(), Some(topic), topic.meta.title.as_str())),
        )
        .collect();
    children.sort_by(|a, b| a.0.cmp(b.0));
    for (path, topic, title) in children {
        match topic {
            Some(topic) => {
                lines.push(format!("{indent}- [{}]({path}/{})", plain_text(title), repo::README_FILE));
                for (note, meta) in published(topic) {
                    lines.push(format!("{indent}    - [{}]({path}/{}.md)", plain_text(&meta.title), note.stem));
                }
            }
            None => lines.push(format!("{indent}- [{}]()", plain_text(title))),
        }
        menu(repo, path, depth + 1, lines);
    }
}

/// The mdBook sources, as (path inside src/, content): SUMMARY.md, the
/// site's own pages, and per topic its page and its reviewed notes.
pub fn sources(repo: &Repo, title: &str) -> Vec<(String, String)> {
    sources_with(repo, title, None)
}

/// The mdBook sources, with links to the draft notes on the draft preview at
/// `drafts_url` (the site without drafts; see [`drafts_url`]).
pub fn sources_with(repo: &Repo, title: &str, drafts_url: Option<&str>) -> Vec<(String, String)> {
    let local = Local::new(repo);
    let mut files = Vec::new();
    let mut any_drafts = false;
    for topic in &repo.topics {
        let notes = published(topic);
        let stems: Vec<&str> = notes.iter().map(|(note, _)| note.stem.as_str()).collect();
        let draft_stems: Vec<&str> = topic
            .notes
            .iter()
            .filter(|note| note.meta.as_ref().is_some_and(|meta| meta.status == NoteStatus::Draft))
            .map(|note| note.stem.as_str())
            .collect();
        let base = drafts_url.map(|url| format!("{url}/{}", topic.meta.path));
        let drafts = base.as_deref().filter(|_| !draft_stems.is_empty()).map(|base| Drafts { base, stems: &draft_stems });
        any_drafts |= drafts.is_some();
        let assets = asset_names(repo, &topic.meta);
        let links = Links { prefix: "", stems: &stems, assets: &assets, drafts };
        for (note, meta) in &notes {
            files.push((format!("{}/{}.md", topic.meta.path, note.stem), note_page(&topic.meta, meta, &note.body, &links, &local)));
        }
        files.push((format!("{}/{}", topic.meta.path, repo::README_FILE), topic_page(repo, topic, &notes, drafts)));
    }
    files.push(("SUMMARY.md".into(), summary(repo)));
    files.push(("README.md".into(), home_page(repo, title, drafts_url.filter(|_| any_drafts))));
    files.push((format!("{ROADMAP_PAGE}.md"), roadmap_page(repo)));
    files.push((format!("{ATLAS_PAGE}.md"), atlas_page(repo)));
    files.push((format!("{GLOSSARY_PAGE}.md"), glossary_page(repo)));
    files.into_iter().map(|(path, text)| (path, no_mdbook_commands(&text))).collect()
}

// ---------------------------------------------------------------- practice items

/// The practice items of the Today page (practice/questions.json): the
/// units (topics with reviewed items, then the glossary), the published
/// notes the items link to, and the reviewed items with what the page
/// needs to ask them. A code item's tests and starter stay out (paths into
/// the repo); its answer file is given by its name only.
pub fn questions_json(repo: &Repo) -> Value {
    let mut units = Vec::new();
    let mut notes = Map::new();
    let mut items = Vec::new();
    for topic in &repo.topics {
        let unit = &topic.meta.id;
        for (note, meta) in published(topic) {
            notes.insert(meta.id.clone(), json!({ "title": meta.title, "page": note_href(&topic.meta, &note.stem), "unit": unit }));
        }
        let before = items.len();
        for file in topic.practice.iter().filter_map(|doc| doc.doc.as_ref()) {
            for item in file.items.iter().filter(|item| item.status == ItemStatus::Reviewed) {
                let mut entry = Map::new();
                entry.insert("id".into(), json!(item.id));
                entry.insert("unit".into(), json!(unit));
                entry.insert("note".into(), json!(file.note));
                entry.insert("type".into(), json!(item.kind.name()));
                entry.insert("prompt".into(), json!(item.prompt));
                let optional: [(&str, Option<Value>); 12] = [
                    ("part", item.part.map(|part| json!(part))),
                    ("options", item.options.as_ref().map(|options| json!(options))),
                    ("answer", item.answer.as_ref().and_then(toml_number)),
                    ("answer_unit", item.answer_unit.as_ref().map(|unit| json!(unit))),
                    ("tolerance", item.tolerance.map(|value| json!(value))),
                    ("abs_tolerance", item.abs_tolerance.map(|value| json!(value))),
                    ("model_answer", item.model_answer.as_ref().map(|text| json!(text))),
                    ("rubric", item.rubric.as_ref().map(|rubric| json!(rubric))),
                    ("explanation", item.explanation.as_ref().map(|text| json!(text))),
                    ("hint", item.hint.as_ref().map(|text| json!(text))),
                    ("language", item.language.as_ref().map(|text| json!(text))),
                    ("back", item.back.as_ref().map(|text| json!(text))),
                ];
                for (key, value) in optional {
                    if let Some(value) = value {
                        entry.insert(key.into(), value);
                    }
                }
                if let Some(file) = &item.answer_file {
                    let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
                    entry.insert("answer_file".into(), json!(name));
                }
                items.push(Value::Object(entry));
            }
        }
        if items.len() > before {
            units.push(json!({ "code": unit, "name": topic.meta.title, "weight": 1.0 }));
        }
    }
    let terms: Vec<_> = repo.glossary.iter().flat_map(|glossary| &glossary.terms).collect();
    if !terms.is_empty() {
        units.push(json!({ "code": GLOSSARY_UNIT, "name": "Glossary", "weight": 1.0 }));
        notes.insert(GLOSSARY_NOTE.into(), json!({ "title": "Glossary", "page": format!("{GLOSSARY_PAGE}.html"), "unit": GLOSSARY_UNIT }));
        for term in terms {
            items.push(json!({
                "id": glossary_id(&term.abbr),
                "unit": GLOSSARY_UNIT,
                "note": GLOSSARY_NOTE,
                "type": "card",
                "prompt": term.abbr,
                "back": format!("**{}**\n\n{}", term.meaning, term.explain),
            }));
        }
    }
    json!({ "version": 2, "units": units, "notes": notes, "items": items })
}

fn toml_number(value: &toml::Value) -> Option<Value> {
    match value {
        toml::Value::Integer(number) => Some(json!(number)),
        toml::Value::Float(number) => Some(json!(number)),
        _ => None,
    }
}

// ---------------------------------------------------------------- audits

/// Forbidden words and secrets in a text, as problems of `path`.
fn problems_in(repo: &Repo, path: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    // Folded once: a page is long and the list of words may be too.
    let folded = text::word_text(text);
    for word in repo.privacy.forbidden() {
        if text::contains_folded(&folded, &text::word_text(word)) {
            problems.push(format!("{path}: contains {}, a word listed in privacy.toml or KB_PRIVACY_NAMES", check::redacted(word)));
        }
    }
    for (line, what) in text::secrets(text) {
        problems.push(format!("{path}: line {line} looks like {what}"));
    }
    problems
}

/// The pages kb is about to write: no forbidden word, no secret. Links to
/// this machine (local.toml) are taken out first.
pub fn audit_sources(repo: &Repo, files: &[(String, String)]) -> Vec<String> {
    files.iter().flat_map(|(path, text)| problems_in(repo, path, &LOCAL_LINK.replace_all(text, LOCAL_LINK_SAFE))).collect()
}

static SCRIPT_OR_STYLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(script|style)\b.*?</(script|style)>").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());

/// What the output may not hold: other file types (the topics' resources
/// are PDFs, slides, archives), PNGs other than the icons, and forbidden
/// words or secrets in the pages, scripts and data. Returns every problem.
pub fn audit(repo: &Repo, out: &Path, files: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    for file in files {
        let name = file.rsplit('/').next().unwrap_or(file);
        let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase());
        let allowed = match extension.as_deref() {
            _ if name.starts_with('.') => name == ".nojekyll",
            None => false,
            Some("png") => file.starts_with("icons/") || name.starts_with("favicon") || file.contains("/assets/"),
            // The notes' own images.
            Some("gif") => file.contains("/assets/"),
            // mdBook ships its fonts with their licences.
            Some("txt") => file.starts_with("fonts/"),
            Some(extension) => WEB_FILES.contains(&extension),
        };
        if !allowed {
            problems.push(format!("{file}: not a web file kb build expects; resources of the topics never go on the site"));
            continue;
        }
        if !matches!(extension.as_deref(), Some("html" | "js" | "json" | "svg")) {
            continue;
        }
        let Ok(content) = fs::read_to_string(out.join(file)) else {
            problems.push(format!("{file}: cannot be read"));
            continue;
        };
        let text = if extension.as_deref() == Some("html") {
            TAG.replace_all(&SCRIPT_OR_STYLE.replace_all(&content, " "), " ").replace("&nbsp;", " ")
        } else {
            content
        };
        problems.extend(problems_in(repo, file, &text));
    }
    problems
}

// ---------------------------------------------------------------- building

/// Empties a folder kb wrote before (it holds the marker), or creates it.
/// A folder kb did not write is never deleted.
fn fresh_dir(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        if !dir.join(MARKER).is_file() {
            return Err(format!("{} was not written by kb build; move it away first", dir.display()));
        }
        fs::remove_dir_all(dir).map_err(|error| format!("cannot empty {}: {error}", dir.display()))?;
    }
    fs::create_dir_all(dir).map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    fs::write(dir.join(MARKER), "Written by kb build, and written again on every build.\n")
        .map_err(|error| format!("cannot write in {}: {error}", dir.display()))
}

/// Writes the mdBook sources into `<site>/src`, replacing the last build's,
/// after auditing them. Returns how many notes went in.
pub fn write_sources(repo: &Repo, site: &Path) -> Result<usize, String> {
    if repo.privacy.forbidden().is_empty() {
        return Err("no forbidden words to scan for, so nothing is built: list them in privacy.toml or KB_PRIVACY_NAMES \
                    (in CI, the repo secret KB_PRIVACY_NAMES)"
            .into());
    }
    let config = config(site)?;
    let title = config
        .title
        .clone()
        .or_else(|| repo.roadmap.as_ref().map(|roadmap| roadmap.site.title.clone()))
        .unwrap_or_else(|| "Knowledge".into());
    let files = sources_with(repo, &title, drafts_url().as_deref());
    let images = assets(repo, &files);
    let mut problems = audit_sources(repo, &files);
    for (path, from) in &images {
        if path.ends_with(".svg") {
            match fs::read_to_string(from) {
                Ok(text) => problems.extend(problems_in(repo, path, &text)),
                Err(error) => problems.push(format!("{path}: cannot be read ({error})")),
            }
        }
    }
    if !problems.is_empty() {
        return Err(format!("these pages must not be built:\n  {}", problems.join("\n  ")));
    }
    let dir = config.src;
    fresh_dir(&dir)?;
    let notes = repo.topics.iter().map(|topic| published(topic).len()).sum();
    for (path, content) in files {
        let path = dir.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    for (path, from) in images {
        let path = dir.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::copy(&from, &path).map_err(|error| format!("cannot copy {}: {error}", from.display()))?;
    }
    Ok(notes)
}

/// Runs `mdbook build` on the site folder.
pub fn run_mdbook(site: &Path) -> Result<(), String> {
    // mdBook and its plugins do not need the words.
    let status = Command::new("mdbook").arg("build").arg(site).env_remove("KB_PRIVACY_NAMES").status().map_err(|error| {
        format!("cannot run mdbook ({error}); install mdbook and mdbook-katex, see tools/kb/README.md, or pass --sources-only")
    })?;
    if status.success() { Ok(()) } else { Err("mdbook build failed".into()) }
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    let entries = fs::read_dir(from).map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    fs::create_dir_all(to).map_err(|error| format!("cannot create {}: {error}", to.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", from.display()))?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            fs::copy(&source, &target).map_err(|error| format!("cannot copy {}: {error}", source.display()))?;
        }
    }
    Ok(())
}

/// Every file under `dir`, as sorted paths with `/`.
fn files_under(dir: &Path) -> Result<Vec<String>, String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        for entry in fs::read_dir(dir).map_err(|error| format!("cannot read {}: {error}", dir.display()))? {
            let path = entry.map_err(|error| format!("cannot read {}: {error}", dir.display()))?.path();
            if path.is_dir() {
                walk(root, &path, out)?;
            } else {
                out.push(path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/"));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(dir, dir, &mut files)?;
    files.sort();
    Ok(files)
}

/// A short stable hash of the output, for the service worker's cache name.
fn version(out: &Path, files: &[String]) -> Result<String, String> {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |bytes: &[u8]| {
        for byte in bytes {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for file in files {
        add(file.as_bytes());
        add(&[0]);
        add(&fs::read(out.join(file)).map_err(|error| format!("cannot read {file}: {error}"))?);
    }
    Ok(format!("{hash:016x}"))
}

/// Mermaid's browser build, as npm installs it (site/package.json).
const MERMAID_FILE: &str = "node_modules/mermaid/dist/mermaid.min.js";
/// Where it goes in the site; mermaid-init.js loads it from there.
pub const MERMAID_OUT: &str = "mermaid/mermaid.min.js";

/// Copies Mermaid into the site from the site folder's node_modules, else
/// the repo's site/node_modules. Without it, diagrams show as their code.
/// Returns whether it was there.
pub fn copy_mermaid(root: &Path, site: &Path, out: &Path) -> Result<bool, String> {
    let Some(from) = [site.join(MERMAID_FILE), root.join(SITE_DIR).join(MERMAID_FILE)].into_iter().find(|path| path.is_file()) else {
        return Ok(false);
    };
    let to = out.join(MERMAID_OUT);
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::copy(&from, &to).map_err(|error| format!("cannot copy {}: {error}", from.display()))?;
    Ok(true)
}

/// After mdBook: copies the app files into the output, writes the practice
/// items, audits it all, and writes the service worker with the list of
/// files to keep offline. Returns the number of files in the site.
pub fn finish(repo: &Repo, site: &Path) -> Result<usize, String> {
    let out = config(site)?.out;
    if !out.is_dir() {
        return Err(format!("{} does not exist; run mdbook first", out.display()));
    }
    // mdBook copies other files of the sources, such as kb's marker.
    let _ = fs::remove_file(out.join(MARKER));
    let statics = site.join(STATIC_DIR);
    if statics.is_dir() {
        copy_dir(&statics, &out)?;
    }
    copy_mermaid(&repo.root, site, &out)?;
    let practice = out.join(PRACTICE_DIR);
    fs::create_dir_all(&practice).map_err(|error| format!("cannot create {}: {error}", practice.display()))?;
    let questions = serde_json::to_string(&questions_json(repo)).map_err(|error| error.to_string())?;
    fs::write(practice.join(QUESTIONS_FILE), questions).map_err(|error| format!("cannot write {QUESTIONS_FILE}: {error}"))?;
    let files: Vec<String> = files_under(&out)?.into_iter().filter(|file| file != SERVICE_WORKER).collect();
    let problems = audit(repo, &out, &files);
    if !problems.is_empty() {
        return Err(format!("the site was built but must not be used:\n  {}", problems.join("\n  ")));
    }
    let code = site.join(SERVICE_WORKER);
    let code = fs::read_to_string(&code).map_err(|error| format!("cannot read {}: {error}", code.display()))?;
    let list = serde_json::to_string(&files).map_err(|error| error.to_string())?;
    let worker = format!("// Written by kb build.\nconst VERSION = \"{}\";\nconst FILES = {list};\n\n{code}", version(&out, &files)?);
    fs::write(out.join(SERVICE_WORKER), worker).map_err(|error| format!("cannot write {SERVICE_WORKER}: {error}"))?;
    Ok(files.len() + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test repo of the site (site/test/fixture), with one forbidden
    /// word that it does not hold.
    fn fixture() -> Repo {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../site/test/fixture");
        let mut repo = Repo::load(&root);
        repo.privacy.names.push("Placeholder Person".into());
        repo
    }

    fn links<'a>(prefix: &'a str, stems: &'a [&'a str], assets: &'a [String]) -> Links<'a> {
        Links { prefix, stems, assets, drafts: None }
    }

    fn page<'a>(files: &'a [(String, String)], path: &str) -> &'a str {
        &files.iter().find(|(file, _)| file == path).unwrap_or_else(|| panic!("no page {path}")).1
    }

    #[test]
    fn links_that_only_work_in_the_repo_become_text() {
        let body = "See [slides](../03_resources/a.pdf), [web](https://example.org), [note 4](04_inverters.md#a), \
                    [old](09_old.md) and ![figure](img/a.png).\n```\n[code](x.pdf)\n```\n`[span](y.pdf)` [part](#summary)\n\
                    [ref]: ../03_resources/b.pdf\n";
        let out = site_body(body, &links("", &["04_inverters"], &[]), false);
        assert_eq!(
            out,
            "See slides, [web](https://example.org), [note 4](04_inverters.md#a), old and figure.\n```\n[code](x.pdf)\n```\n\
             `[span](y.pdf)` [part](#summary)\n"
        );
        // From a topic's README, the notes are in 01_learning/.
        let readme = links("01_learning/", &["04_inverters"], &[]);
        assert_eq!(site_body("[n](01_learning/04_inverters.md)\n", &readme, false), "[n](04_inverters.md)\n");
        assert_eq!(site_body("[n](01_learning/05_draft.md)\n", &readme, false), "n\n");
    }

    #[test]
    fn note_paths_in_code_become_links() {
        let readme = links("01_learning/", &["04_inverters"], &[]);
        assert_eq!(
            site_body("| 04 | `01_learning/04_inverters.md` | `01_learning/05_planned.md` | `make all` |\n", &readme, false),
            "| 04 | [`01_learning/04_inverters.md`](04_inverters.md) | `01_learning/05_planned.md` | `make all` |\n"
        );
        // Already a link's text, unclosed, or in a code block: left alone.
        let body = "[`01_learning/04_inverters.md`](01_learning/04_inverters.md) and `01_learning/04_inverters.md\n\
                    ```\n`01_learning/04_inverters.md`\n```\n";
        assert_eq!(
            site_body(body, &readme, false),
            "[`01_learning/04_inverters.md`](04_inverters.md) and `01_learning/04_inverters.md\n```\n`01_learning/04_inverters.md`\n```\n"
        );
        // A draft note goes to its page on the draft preview.
        let drafts = Drafts { base: "https://drafts.example.pages.dev/02_Software/T", stems: &["05_draft"] };
        let readme = Links { drafts: Some(drafts), ..links("01_learning/", &["04_inverters"], &[]) };
        assert_eq!(
            site_body("`01_learning/05_draft.md` and [d](01_learning/05_draft.md#a)\n", &readme, false),
            "[`01_learning/05_draft.md`](https://drafts.example.pages.dev/02_Software/T/05_draft.html) and \
             [d](https://drafts.example.pages.dev/02_Software/T/05_draft.html#a)\n"
        );
    }

    #[test]
    fn a_site_with_a_draft_preview_links_its_drafts() {
        let repo = fixture();
        let files = sources_with(&repo, "Test", Some("https://drafts.example.pages.dev"));
        assert!(audit_sources(&repo, &files).is_empty());
        assert!(!files.iter().any(|(path, _)| path.ends_with("02_generated_file_lists.md")), "the draft stays off the site");
        let topic = page(&files, "02_Software/05_Build-System/02_Make-CMake/README.md");
        assert!(
            topic.contains(
                "<li class=\"kb-draft\"><span class=\"kb-num\">02</span><a class=\"kb-planned-title\" \
             href=\"https://drafts.example.pages.dev/02_Software/05_Build-System/02_Make-CMake/02_generated_file_lists.html\">\
             Generated file lists</a></li>"
            ),
            "{topic}"
        );
        assert!(page(&files, "README.md").contains("<a href=\"https://drafts.example.pages.dev/\">Draft notes</a></div>"));
        // Without a preview, nothing points at one.
        let files = sources(&repo, "Test");
        assert!(!files.iter().any(|(_, text)| text.contains("drafts.example") || text.contains("kb-draft\"")));
    }

    #[test]
    fn alerts_become_callouts_and_details_stay() {
        let body = "Text.\n\n> [!TIP]\n> Keep **one** idea.\n>\n> - a [link](../03_resources/x.pdf)\n\nAfter.\n\n\
                    > [!warning]  \n> Careful.\n> A plain quote.\n\n```md\n> [!NOTE]\n```\n\n\
                    <details>\n<summary>Derivation</summary>\n\nSee [web](https://example.org).\n\n</details>\n";
        assert_eq!(
            site_body(body, &links("", &[], &[]), false),
            "Text.\n\n<div class=\"kb-callout kb-callout-tip\">\n<p class=\"kb-callout-title\">Tip</p>\n\nKeep **one** idea.\n\n- a link\n\n</div>\n\
             \nAfter.\n\n<div class=\"kb-callout kb-callout-warning\">\n<p class=\"kb-callout-title\">Warning</p>\n\nCareful.\nA plain quote.\n\n</div>\n\
             \n```md\n> [!NOTE]\n```\n\n<details>\n<summary>Derivation</summary>\n\nSee [web](https://example.org).\n\n</details>\n"
        );
    }

    #[test]
    fn images_of_assets_stay_and_are_copied() {
        let names = vec!["01_x-graph.svg".to_string(), "01_x-run.gif".to_string()];
        let note = links("", &[], &names);
        assert_eq!(
            site_body("![g](assets/01_x-graph.svg) ![r](./assets/01_x-run.gif) ![m](assets/01_x-gone.svg)\n", &note, false),
            "![g](assets/01_x-graph.svg) ![r](assets/01_x-run.gif) m\n"
        );
        let readme = links("01_learning/", &[], &names);
        assert_eq!(site_body("![g](01_learning/assets/01_x-graph.svg)\n", &readme, false), "![g](assets/01_x-graph.svg)\n");

        let dir = crate::testdir::TestDir::new();
        dir.write("roadmap.toml", "[site]\ntitle = \"T\"\nspec_release = \"R19-11\"\n\n[[topic]]\nid = \"t\"\npath = \"01_A/02_T\"\ntitle = \"T\"\ngroup = \"A\"\nzone = \"z\"\npriority = \"required\"\nlink = false\nadded = false\n");
        dir.write("01_A/02_T/01_learning/assets/01_x-graph.svg", "<svg/>");
        dir.write("01_A/02_T/01_learning/assets/01_x-unused.svg", "<svg/>");
        let repo = Repo::load(dir.path());
        let pages = vec![
            ("01_A/02_T/01_x.md".to_string(), "![g](assets/01_x-graph.svg) <img src=\"assets/01_x-graph.svg\">".to_string()),
            ("01_A/02_T/03_Sub/01_y.md".to_string(), "![g](assets/01_x-unused.svg)".to_string()),
        ];
        let found = assets(&repo, &pages);
        assert_eq!(found.len(), 1, "named once, and only by the topic's own pages: {found:?}");
        assert_eq!(found[0].0, "01_A/02_T/assets/01_x-graph.svg");
        assert!(found[0].1.ends_with("01_learning/assets/01_x-graph.svg"));
    }

    #[test]
    fn mermaid_is_copied_when_npm_installed_it() {
        let dir = crate::testdir::TestDir::new();
        let (root, site, out) = (dir.path().join("repo"), dir.path().join("preview"), dir.path().join("preview/book"));
        assert!(!copy_mermaid(&root, &site, &out).unwrap(), "no Mermaid: diagrams stay code");
        dir.write(&format!("repo/site/{MERMAID_FILE}"), "/* mermaid */");
        assert!(copy_mermaid(&root, &site, &out).unwrap(), "from the repo's site folder");
        assert_eq!(fs::read_to_string(out.join(MERMAID_OUT)).unwrap(), "/* mermaid */");
    }

    #[test]
    fn the_output_holds_web_files_and_the_notes_images() {
        let repo = fixture();
        let dir = crate::testdir::TestDir::new();
        dir.write("t/assets/01_x-run.gif", "GIF89a");
        dir.write("t/assets/01_x-graph.svg", "<svg><text>Placeholder Person</text></svg>");
        dir.write("t/slides.pdf", "%PDF");
        dir.write("t/other.gif", "GIF89a");
        let files: Vec<String> =
            ["t/assets/01_x-run.gif", "t/assets/01_x-graph.svg", "t/slides.pdf", "t/other.gif"].map(String::from).to_vec();
        let problems = audit(&repo, dir.path(), &files);
        assert_eq!(problems.len(), 3, "{problems:#?}");
        assert!(problems[0].starts_with("t/assets/01_x-graph.svg: contains \"P…\""));
        assert!(problems[1].starts_with("t/slides.pdf: not a web file") && problems[2].starts_with("t/other.gif: not a web file"));
    }

    #[test]
    fn note_headings_move_up_one_level() {
        let body = "# Cornell Notes\n\n## Topic: T\n\n### Cue Column\n- q\n\n#### 1. Essence\n##### Detail\n```\n# not a heading\n```\n";
        assert_eq!(
            site_body(body, &links("", &[], &[]), true),
            "## Cue Column\n- q\n\n### 1. Essence\n#### Detail\n```\n# not a heading\n```\n"
        );
    }

    #[test]
    fn text_titles_and_urls_are_escaped() {
        assert_eq!(plain_text("a [b] $c$"), "a \\[b\\] \\$c\\$");
        assert_eq!(escape_html("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
        assert_eq!(url_path(Path::new("/x/A B#1.pdf")), "x/A%20B%231.pdf");
        assert_eq!(planned_title("03_toolchain_files"), "Toolchain files");
        assert_eq!(planned_title("07_NeoOs"), "NeoOs");
        assert_eq!(planned_title("05_bsw_scheduler"), "BSW scheduler");
        assert_eq!(planned_title("06_multicore_rte_and_ioc"), "Multicore RTE and IOC");
        assert_eq!(planned_title("04_os_hooks_and_a2l"), "OS hooks and A2L");
        assert_eq!(planned_title("02_rte_api"), "RTE API");
        assert_eq!(planned_title("02_nvram_manager"), "NVRAM manager");
        assert_eq!(planned_title("01_pdu_concept_and_stack_overview"), "PDU concept and stack overview");
        assert_eq!(planned_title("05_asil_and_wcet_of_mpu_tasks"), "ASIL and WCET of MPU tasks");
        assert_eq!(planned_title("03_sws_and_srs_documents"), "SWS and SRS documents");
        assert_eq!(no_mdbook_commands("{{#include ../x}}"), "\\{{#include ../x}}");
    }

    #[test]
    fn the_fixture_passes_kb_check() {
        let repo = fixture();
        let report = crate::check(&repo);
        let errors: Vec<String> =
            report.sorted().into_iter().filter(|diagnostic| diagnostic.severity == crate::Severity::Error).map(|d| d.to_string()).collect();
        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn pages_of_a_published_build() {
        let repo = fixture();
        let files = sources(&repo, "Test");
        assert!(audit_sources(&repo, &files).is_empty());
        let note = page(&files, "02_Software/05_Build-System/02_Make-CMake/01_dependency_driven_builds.md");
        assert!(note.starts_with("# Dependency-driven builds\n\n## Cue Column\n"), "{note}");
        assert!(note.contains("### 1. Essence") && note.contains("#### Where the lists live") && !note.contains("Cornell"));
        assert!(note.contains("[manual](https://www.gnu.org/software/make/manual/)") && note.contains("the vendor slides."));
        assert!(note.ends_with(
            "\n---\n\n<p class=\"kb-sources\" data-note=\"make-cmake-n-01-dependency-driven-builds\" data-unit=\"make-cmake\">\
             Sources: AUTOSAR R19-11 SWS_BSWGeneral §7.1; reference package NeoOs/Os</p>\n"
        ));
        assert!(note.contains("<div class=\"kb-callout kb-callout-tip\">") && note.contains("```mermaid\nflowchart LR"));
        assert!(note.contains("![A changed header makes three objects stale](assets/01_dependency_driven_builds-rebuild.svg)"));
        let images = assets(&repo, &files);
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].0, "02_Software/05_Build-System/02_Make-CMake/assets/01_dependency_driven_builds-rebuild.svg");
        assert!(!files.iter().any(|(path, _)| path.ends_with("02_generated_file_lists.md")), "no draft note");
        let topic = page(&files, "02_Software/05_Build-System/02_Make-CMake/README.md");
        assert!(topic.contains("<div class=\"kb-course\" data-unit=\"make-cmake\"></div>"));
        assert!(topic.contains(
            "data-note=\"make-cmake-n-01-dependency-driven-builds\" data-items=\"4\"><a href=\"01_dependency_driven_builds.html\">"
        ));
        assert!(topic.contains("<ul class=\"kb-planned\">") && topic.contains("Toolchain files") && topic.contains("Generated file lists"));
        assert!(topic.contains("[CMake](02_Cmake/index.md)") && topic.contains("## Overview"));
        assert!(topic.contains("GNU Make manual") && !topic.contains("Embedded-Engineering-Roadmap.md"));
        let roadmap = page(&files, "roadmap.md");
        assert!(roadmap.contains(
            "<a class=\"kb-chip kb-required kb-linked\" data-topic=\"make-cmake\" href=\"02_Software/05_Build-System/02_Make-CMake/index.html\">\
             Make / CMake<span class=\"kb-chip-notes\">1</span></a>"
        ));
        assert!(roadmap.contains("<a class=\"kb-chip kb-optional kb-nested\" data-topic=\"cmake\""));
        assert!(roadmap.contains("<div class=\"kb-group\"><div class=\"kb-group-title\">Build System</div><div class=\"kb-chips\">"));
        let block = &roadmap[roadmap.find("<div class=\"kb-roadmap\">").unwrap()..];
        assert!(!block.trim_end().contains("\n\n"), "the roadmap is one HTML block");
        assert!(page(&files, "atlas.md").contains(
            "<a href=\"05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/07_NeoOs.html\">NeoOs</a>"
        ));
        assert!(page(&files, "glossary.md").contains("<tr id=\"bsw\"><td><b>BSW</b></td><td>Basic Software</td>"));
        let summary = page(&files, "SUMMARY.md");
        assert!(
            summary.contains(
                "\n# Software\n\n- [Build System]()\n    - [Make / CMake](02_Software/05_Build-System/02_Make-CMake/README.md)\n        \
                 - [Dependency-driven builds](02_Software/05_Build-System/02_Make-CMake/01_dependency_driven_builds.md)\n        \
                 - [CMake](02_Software/05_Build-System/02_Make-CMake/02_Cmake/README.md)\n"
            ),
            "{summary}"
        );
        let home = page(&files, "README.md");
        assert!(home.contains("<div class=\"kb-home-links\">") && home.contains("<div><b>3</b><span>topics</span></div>"));
        assert!(
            home.contains("<div><b>5</b><span>practice items</span></div><div><b>2</b><span>glossary cards</span></div>"),
            "the glossary's cards are counted apart from the notes' items: {home}"
        );
    }

    #[test]
    fn a_draft_preview_marks_its_drafts() {
        let mut repo = fixture();
        assert_eq!(show_drafts(&mut repo), (1, 1));
        let files = sources(&repo, "Test");
        let draft = page(&files, "02_Software/05_Build-System/02_Make-CMake/02_generated_file_lists.md");
        assert!(draft.starts_with(&format!("# Generated file lists (draft)\n\n{DRAFT_NOTICE}\n\n## Cue Column")), "{draft}");
        let topic = page(&files, "02_Software/05_Build-System/02_Make-CMake/README.md");
        assert!(topic.contains(
            "<span class=\"kb-title\">Generated file lists</span><span class=\"kb-meta\">1 item · ~1′ read<span class=\"kb-tag\">draft</span>"
        ));
        let questions = questions_json(&repo);
        assert!(questions["items"].as_array().unwrap().iter().any(|item| item["prompt"].as_str().unwrap().starts_with("*(draft)* ")));
    }

    #[test]
    fn questions_hold_reviewed_items_and_glossary_cards() {
        let repo = fixture();
        let questions = questions_json(&repo);
        let ids: Vec<&str> = questions["items"].as_array().unwrap().iter().map(|item| item["id"].as_str().unwrap()).collect();
        assert_eq!(
            ids,
            [
                "make-cmake-q-0001",
                "make-cmake-q-0002",
                "make-cmake-q-0003",
                "make-cmake-q-0004",
                "atlas-system-services-q-0001",
                "glossary-os",
                "glossary-bsw"
            ]
        );
        let units: Vec<&str> = questions["units"].as_array().unwrap().iter().map(|unit| unit["code"].as_str().unwrap()).collect();
        assert_eq!(units, ["make-cmake", "atlas-system-services", "glossary"]);
        assert_eq!(questions["items"][1]["back"], "Generated file groups and option files.");
        assert_eq!(questions["items"][1]["part"], 2);
        assert_eq!(questions["items"][5]["back"], "**Operating System**\n\nSchedules tasks and interrupts from a static configuration.");
        assert_eq!(
            questions["notes"]["make-cmake-n-01-dependency-driven-builds"]["page"],
            "02_Software/05_Build-System/02_Make-CMake/01_dependency_driven_builds.html"
        );
        assert_eq!(questions["notes"]["glossary"]["page"], "glossary.html");
    }

    #[test]
    fn forbidden_words_and_local_links_in_the_audit() {
        let mut repo = fixture();
        repo.privacy.names.push("Dependency".into());
        let files = sources(&repo, "Test");
        let problems = audit_sources(&repo, &files);
        assert!(
            problems.iter().any(|problem| problem.contains("01_dependency_driven_builds.md") && problem.contains("\"D…\" (10 characters)"))
        );
        assert!(problems.iter().all(|problem| !problem.contains("Dependency")), "the word itself is never shown");
        // A link to this machine is taken out before the audit; the text is not.
        let repo = fixture();
        let local = vec![(
            "a.md".to_string(),
            "<a class=\"kb-local\" href=\"file:///C:/Users/Placeholder%20Person/x.pdf\">x</a> Placeholder_Person".to_string(),
        )];
        assert_eq!(audit_sources(&repo, &local).len(), 1, "only the text outside the link");
        let inside = vec![("a.md".to_string(), "<a class=\"kb-local\" href=\"file:///C:/Placeholder_Person/x.pdf\">x</a>".to_string())];
        assert!(audit_sources(&repo, &inside).is_empty());
    }
}
