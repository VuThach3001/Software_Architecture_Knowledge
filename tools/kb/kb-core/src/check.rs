//! `kb check`: every rule of docs/FORMAT.md that can be checked by a program.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use crate::diag::Report;
use crate::index;
use crate::model::{Item, ItemSource, ItemType, NoteKind, NoteStatus, Package, PrivacyFile, RoadmapFile, Topic};
use crate::repo::{self, Note, PracticeDoc, Repo, TOPIC_DIRS, TopicDir, exists_exact, parent_of};
use crate::text::{self, Line};

pub const HEADING_TITLE: &str = "Cornell Notes";
pub const TOPIC_PREFIX: &str = "Topic: ";
pub const HEADING_CUES: &str = "Cue Column";
pub const HEADING_NOTES: &str = "Notes Section";
pub const PART_ESSENCE: &str = "1. Essence";
pub const PART_REFERENCE: &str = "2. In the Reference Package";
pub const PART_EXAMPLE: &str = "3. Worked Example";
pub const PART_ELSEWHERE: &str = "4. Elsewhere";
pub const HEADING_SUMMARY: &str = "Summary Section";
/// What an AI leaves in the Summary Section: the summary is mine.
pub const SUMMARY_PLACEHOLDER: &str = "(I write this part myself, from memory, after practising.)";
/// The `#####` headings of a package page, inside part 2.
pub const PACKAGE_HEADINGS: [&str; 9] = [
    "Purpose",
    "Position",
    "Folder tree",
    "Files by role",
    "Configuration and generated output",
    "Interfaces in and out",
    "Scheduling",
    "AUTOSAR mapping",
    "Related topics",
];
pub const NOTE_WORD_LIMIT: usize = 1500;
pub const FENCE_LINE_LIMIT: usize = 15;
/// Glossary cards are practised as a unit of their own.
pub const GLOSSARY_UNIT: &str = "glossary";
/// An image of a note above this size is a warning: animated SVG or a
/// smaller picture loads faster.
pub const ASSET_SIZE_LIMIT: u64 = 2 * 1024 * 1024;
/// The kinds of image a note may embed.
pub const ASSET_TYPES: [&str; 3] = ["svg", "png", "gif"];

/// Option texts that are not allowed in an MCQ (compared case-free, as whole words).
const BANNED_OPTIONS: &[&str] = &["all of the above", "none of the above", "all of these", "none of these"];

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

static ID: LazyLock<Regex> = LazyLock::new(|| regex(r"^[a-z0-9]+(-[a-z0-9]+)*$"));
static NOTE_STEM: LazyLock<Regex> = LazyLock::new(|| regex(r"^\d{2}_[a-z0-9]+(_[a-z0-9]+)*$"));
static PACKAGE_STEM: LazyLock<Regex> = LazyLock::new(|| regex(r"^\d{2}_([A-Za-z0-9_]+)$"));
static RELEASE: LazyLock<Regex> = LazyLock::new(|| regex(r"^R[0-9]+([.-][0-9]+)*$"));
static SPEC_REF: LazyLock<Regex> = LazyLock::new(|| regex(r"^(R[0-9]+(?:[.-][0-9]+)*):([A-Za-z0-9_]+)$"));
static HTML_COMMENT: LazyLock<Regex> = LazyLock::new(|| regex(r"(?s)<!--.*?-->"));
/// An image in Markdown, `![alt](target)`, or in HTML, `<img src="target">`.
static IMAGE: LazyLock<Regex> = LazyLock::new(|| regex(r#"!\[[^\]]*\]\(\s*<?([^)\s>]*)|<img\b[^>]*?\bsrc\s*=\s*"([^"]*)""#));
static WEB_URL: LazyLock<Regex> = LazyLock::new(|| regex(r"^https://[^\s/]+\.[^\s]+$"));
static DOCUMENT: LazyLock<Regex> = LazyLock::new(|| regex(r"^[A-Za-z0-9_]+$"));

/// The glossary card id of a term: `glossary-<abbr in kebab case>`.
pub fn glossary_id(abbr: &str) -> String {
    format!("{GLOSSARY_UNIT}-{}", text::kebab(abbr))
}

/// The note id for a file of a topic: `<topic id>-n-<file stem in kebab case>`.
pub fn note_id(topic: &str, stem: &str) -> String {
    format!("{topic}-n-{}", text::kebab(stem))
}

/// True when a note's file name is right: two digits, `_`, lower-case words
/// joined by `_`; or, for a package page, two digits, `_` and the package name.
pub fn stem_ok(stem: &str, is_package: impl Fn(&str) -> bool) -> bool {
    NOTE_STEM.is_match(stem) || PACKAGE_STEM.captures(stem).is_some_and(|caps| is_package(&caps[1]))
}

/// "R19-11:SWS_OS" → ("R19-11", "SWS_OS").
pub fn split_spec(spec: &str) -> Option<(&str, &str)> {
    let caps = SPEC_REF.captures(spec)?;
    Some((caps.get(1)?.as_str(), caps.get(2)?.as_str()))
}

/// True when `rel` is a relative path that stays inside the folder it is relative to.
pub fn stays_inside(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.contains(['\\', ':'])
        && Path::new(rel).components().all(|component| matches!(component, std::path::Component::Normal(_)))
}

/// Runs every check. Includes the problems found while loading.
pub fn check(repo: &Repo) -> Report {
    let mut report = Report { items: repo.report.items.clone() };
    let context = Context::new(repo);
    let mut ids: HashMap<String, String> = HashMap::new();
    if let Some(roadmap) = &repo.roadmap {
        check_roadmap(&context, roadmap, &mut ids, &mut report);
        check_tree(&context, roadmap, &mut report);
        check_index(repo, roadmap, &mut report);
    }
    check_architecture(&context, &mut report);
    check_glossary(&context, &mut ids, &mut report);
    for topic in &repo.topics {
        check_topic(&context, topic, &mut ids, &mut report);
    }
    check_files(repo, &mut report);
    report
}

// ---------------------------------------------------------------- context

/// What the checks look things up in.
struct Context<'a> {
    repo: &'a Repo,
    topics: BTreeMap<&'a str, &'a Topic>,
    packages: BTreeMap<&'a str, &'a Package>,
    /// Topic paths and group folder paths of roadmap.toml.
    topic_paths: BTreeSet<&'a str>,
    folder_paths: BTreeSet<&'a str>,
    local: Local,
}

impl<'a> Context<'a> {
    fn new(repo: &'a Repo) -> Context<'a> {
        Context {
            repo,
            topics: repo.roadmap.iter().flat_map(|roadmap| &roadmap.topics).map(|topic| (topic.id.as_str(), topic)).collect(),
            packages: repo.architecture.iter().flat_map(|file| &file.packages).map(|package| (package.name.as_str(), package)).collect(),
            topic_paths: repo.roadmap.iter().flat_map(|roadmap| &roadmap.topics).map(|topic| topic.path.as_str()).collect(),
            folder_paths: repo.roadmap.iter().flat_map(|roadmap| &roadmap.folders).map(|folder| folder.path.as_str()).collect(),
            local: Local::new(repo),
        }
    }

    fn is_package(&self, name: &str) -> bool {
        self.packages.contains_key(name)
    }
}

/// The reference package and the AUTOSAR library on this machine, from
/// local.toml; without it, nothing is looked up.
struct Local {
    specs: Option<PathBuf>,
    code: Option<PathBuf>,
    /// privacy.toml, for its masks and Neo names.
    privacy: PrivacyFile,
    /// The PDF file names found under each release folder.
    found: RefCell<HashMap<String, Option<BTreeSet<String>>>>,
}

impl Local {
    fn new(repo: &Repo) -> Local {
        let paths = repo.local.as_ref().map(|local| &local.paths);
        let dir = |value: Option<&String>| value.map(PathBuf::from).filter(|path| path.is_dir());
        Local {
            specs: dir(paths.and_then(|paths| paths.autosar_specs.as_ref())),
            code: dir(paths.and_then(|paths| paths.reference_package.as_ref())),
            privacy: repo.privacy.clone(),
            found: RefCell::new(HashMap::new()),
        }
    }

    /// None when there is no library to look in; else whether the release
    /// folder holds `AUTOSAR_<document>.pdf` or `AUTOSAR_CP_<document>.pdf`.
    fn spec_exists(&self, release: &str, document: &str) -> Option<Result<(), String>> {
        let specs = self.specs.as_ref()?;
        let mut found = self.found.borrow_mut();
        let files = found.entry(release.to_string()).or_insert_with(|| {
            let dir = specs.join(release);
            dir.is_dir().then(|| {
                let mut names = BTreeSet::new();
                collect_files(&dir, &mut names);
                names
            })
        });
        Some(match files {
            None => Err(format!("release {release} is not a folder of the AUTOSAR library")),
            Some(names) if names.contains(&format!("AUTOSAR_{document}.pdf")) || names.contains(&format!("AUTOSAR_CP_{document}.pdf")) => {
                Ok(())
            }
            Some(_) => Err(format!("{document} is not in the {release} folder of the AUTOSAR library")),
        })
    }

    /// None when there is no reference package to look in; else whether the
    /// path exists there, with the Neo names and masked words put back.
    fn code_exists(&self, path: &str) -> Option<bool> {
        let root = self.code.as_ref()?;
        let candidates = self.privacy.real_candidates(path);
        Some(candidates.iter().any(|candidate| root.join(candidate).exists()))
    }
}

/// File names under a folder, in any subfolder.
fn collect_files(dir: &Path, names: &mut BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, names);
        } else if let Ok(name) = entry.file_name().into_string() {
            names.insert(name);
        }
    }
}

fn claim_id(id: &str, path: &str, ids: &mut HashMap<String, String>, report: &mut Report) {
    if let Some(first) = ids.get(id) {
        report.error(path, format!("id {id} is also used in {first}; ids are unique and never reused"));
    } else {
        ids.insert(id.to_string(), path.to_string());
    }
}

fn check_spec_ref(context: &Context, spec: &str, path: &str, what: &str, report: &mut Report) {
    match split_spec(spec) {
        None => report.error(path, format!("{what}: \"{spec}\" is not a release and a document like \"R19-11:SWS_OS\"")),
        Some((release, document)) => {
            if let Some(Err(problem)) = context.local.spec_exists(release, document) {
                report.warning(path, format!("{what}: {problem}"));
            }
        }
    }
}

fn check_code_path(context: &Context, package: &str, code_path: &str, path: &str, what: &str, report: &mut Report) {
    if !context.is_package(package) {
        report.error(path, format!("{what}: package {package} is not a package of architecture.toml"));
    }
    if !stays_inside(code_path) {
        report.error(path, format!("{what}: path \"{code_path}\" must be a relative path inside the reference package"));
    } else if context.local.code_exists(code_path) == Some(false) {
        report.warning(path, format!("{what}: path \"{code_path}\" does not exist in the reference package"));
    }
}

// ---------------------------------------------------------------- roadmap.toml

fn check_roadmap(context: &Context, roadmap: &RoadmapFile, ids: &mut HashMap<String, String>, report: &mut Report) {
    const PATH: &str = repo::ROADMAP_FILE;
    let root = &context.repo.root;
    for (key, release) in [("spec_release", Some(&roadmap.site.spec_release)), ("spec_fallback", roadmap.site.spec_fallback.as_ref())] {
        if let Some(release) = release
            && !RELEASE.is_match(release)
        {
            report.error(PATH, format!("site.{key}: \"{release}\" is not a release like \"R19-11\" or \"R4.2.2\""));
        }
    }
    let mut zones = BTreeSet::new();
    for zone in &roadmap.zones {
        if !zones.insert(zone.id.as_str()) {
            report.error(PATH, format!("zone {} is declared twice", zone.id));
        }
    }
    let titles: BTreeMap<&str, &str> = roadmap
        .folders
        .iter()
        .map(|folder| (folder.path.as_str(), folder.title.as_str()))
        .chain(roadmap.topics.iter().map(|topic| (topic.path.as_str(), topic.title.as_str())))
        .collect();
    let mut paths = BTreeSet::new();
    for folder in &roadmap.folders {
        let what = format!("folder {}", folder.path);
        if !paths.insert(folder.path.as_str()) {
            report.error(PATH, format!("{what}: listed twice"));
        }
        check_folder_path(root, &folder.path, &what, report);
        let parent = parent_of(&folder.path);
        if !parent.is_empty() && !context.folder_paths.contains(parent) {
            report.error(PATH, format!("{what}: its parent {parent} is not a [[folder]]"));
        }
        if folder.title.trim().is_empty() {
            report.error(PATH, format!("{what}: title is empty"));
        }
    }
    for topic in &roadmap.topics {
        let what = format!("topic {}", topic.id);
        if !ID.is_match(&topic.id) {
            report.error(PATH, format!("{what}: an id is lower-case letters, digits and `-`"));
        }
        claim_id(&topic.id, PATH, ids, report);
        if !paths.insert(topic.path.as_str()) {
            report.error(PATH, format!("{what}: path {} is listed twice", topic.path));
        }
        check_folder_path(root, &topic.path, &what, report);
        let parent = parent_of(&topic.path);
        if parent.is_empty() || !(context.folder_paths.contains(parent) || context.topic_paths.contains(parent)) {
            report.error(PATH, format!("{what}: its parent folder is neither a [[folder]] nor a [[topic]]"));
        } else if titles.get(parent).is_some_and(|title| *title != topic.group) {
            report
                .warning(PATH, format!("{what}: group \"{}\" is not the title of its parent folder (\"{}\")", topic.group, titles[parent]));
        }
        if topic.title.trim().is_empty() {
            report.error(PATH, format!("{what}: title is empty"));
        }
        if !zones.contains(topic.zone.as_str()) {
            report.error(PATH, format!("{what}: zone \"{}\" is not a declared [[zone]]", topic.zone));
        }
        if let Some(problem) = id_prefix_problem(&topic.path, &topic.id) {
            report.error(PATH, format!("{what}: {problem}"));
        }
        for package in &topic.packages {
            if !context.is_package(package) {
                report.error(PATH, format!("{what}: package {package} is not a package of architecture.toml"));
            }
        }
        for stem in &topic.planned {
            if !stem_ok(stem, |name| context.is_package(name)) {
                report
                    .error(PATH, format!("{what}: planned \"{stem}\" is not a note file name like 01_compile_pipeline (or 07_<package>)"));
            }
        }
        for spec in &topic.spec {
            check_spec_ref(context, spec, PATH, &format!("{what}: spec"), report);
        }
    }
}

fn check_folder_path(root: &Path, path: &str, what: &str, report: &mut Report) {
    if !stays_inside(path) || !exists_exact(root, path) || !root.join(path).is_dir() {
        report.error(repo::ROADMAP_FILE, format!("{what}: the folder does not exist (names are case-sensitive)"));
    } else if !root.join(path).join(repo::README_FILE).is_file() {
        report.error(format!("{path}/{}", repo::README_FILE), "missing: every folder has a README.md");
    }
}

const AUTOSAR_TOPICS: &str = "02_Software/19_AUTOSAR/";
const ECU_TOPICS: &str = "05_Advanced-Topics/03_ECU-Software-Architecture/";

/// Topic ids start with `ar-` under 02_Software/19_AUTOSAR, `ecu-` or
/// `atlas-` under 05_Advanced-Topics/03_ECU-Software-Architecture, and with
/// none of these elsewhere.
pub fn id_prefix_problem(path: &str, id: &str) -> Option<String> {
    let reserved = ["ar-", "ecu-", "atlas-"];
    if path.starts_with(AUTOSAR_TOPICS) {
        (!id.starts_with("ar-")).then(|| format!("a topic under {AUTOSAR_TOPICS} has an id starting with ar-"))
    } else if path.starts_with(ECU_TOPICS) {
        (!(id.starts_with("ecu-") || id.starts_with("atlas-")))
            .then(|| format!("a topic under {ECU_TOPICS} has an id starting with ecu- or atlas-"))
    } else {
        reserved
            .iter()
            .find(|prefix| id.starts_with(*prefix))
            .map(|prefix| format!("the id prefix {prefix} is kept for the AUTOSAR and ECU topics"))
    }
}

/// Every folder of the areas is a [[folder]] or a [[topic]]; inside a topic,
/// only its four folders and the topics nested in it.
fn check_tree(context: &Context, roadmap: &RoadmapFile, report: &mut Report) {
    let root = &context.repo.root;
    let areas: BTreeSet<&str> = roadmap.folders.iter().map(|folder| folder.path.as_str()).filter(|path| !path.contains('/')).collect();
    for name in repo::subfolders(root, "") {
        let is_area = name.len() > 3 && name.as_bytes()[..2].iter().all(u8::is_ascii_digit) && name.as_bytes()[2] == b'_';
        if is_area && !areas.contains(name.as_str()) {
            report.error(&name, "this area folder has no [[folder]] entry in roadmap.toml");
        }
    }
    for area in areas {
        walk_tree(context, area, false, report);
    }
}

/// `unknown` is true below a folder already reported as unknown: the walk
/// goes on, so the topics and folders under it are still checked, but the
/// unknown folders under it are not reported again.
fn walk_tree(context: &Context, path: &str, unknown: bool, report: &mut Report) {
    let root = &context.repo.root;
    let is_topic = context.topic_paths.contains(path);
    for name in repo::subfolders(root, path) {
        let child = format!("{path}/{name}");
        let is_folder = context.folder_paths.contains(child.as_str()) && !is_topic;
        if is_folder || context.topic_paths.contains(child.as_str()) {
            walk_tree(context, &child, false, report);
        } else if is_topic && TOPIC_DIRS.contains(&name.as_str()) {
            // The topic's own folders: their files are checked with the topic.
        } else if is_topic {
            report.error(
                &child,
                format!("a folder inside a topic is one of {} or a nested [[topic]] of roadmap.toml", TOPIC_DIRS.join(", ")),
            );
        } else {
            if !unknown {
                report.error(
                    &child,
                    "this folder is neither a [[folder]] nor a [[topic]] of roadmap.toml (folders are only added, with an entry)",
                );
            }
            walk_tree(context, &child, true, report);
        }
    }
}

/// The README index is what `kb index` writes.
fn check_index(repo: &Repo, roadmap: &RoadmapFile, report: &mut Report) {
    let Ok(readme) = std::fs::read_to_string(repo.root.join(repo::README_FILE)) else { return };
    match index::update(&readme, roadmap) {
        Err(problem) => report.warning(repo::README_FILE, problem),
        Ok(updated) if updated != readme.replace("\r\n", "\n") => {
            report.warning(repo::README_FILE, "the topic index is out of date with roadmap.toml; run kb index")
        }
        Ok(_) => {}
    }
}

// ---------------------------------------------------------------- architecture.toml

fn check_architecture(context: &Context, report: &mut Report) {
    const PATH: &str = repo::ARCHITECTURE_FILE;
    let Some(architecture) = &context.repo.architecture else { return };
    let mut clusters = BTreeMap::new();
    for cluster in &architecture.clusters {
        if clusters.insert(cluster.id, cluster).is_some() {
            report.error(PATH, format!("cluster {} is declared twice", cluster.id));
        }
        if !context.topic_paths.contains(cluster.atlas.as_str()) {
            report.error(PATH, format!("cluster {}: atlas {} is not a [[topic]] of roadmap.toml", cluster.id, cluster.atlas));
        }
    }
    let mut names = BTreeSet::new();
    for package in &architecture.packages {
        let what = format!("package {}", package.name);
        if !names.insert(package.name.as_str()) {
            report.error(PATH, format!("{what}: declared twice"));
        }
        if !package.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || package.name.is_empty() {
            report.error(PATH, format!("{what}: a package name is letters, digits and `_`"));
        }
        for (field, value) in [("title", &package.title), ("purpose", &package.purpose)] {
            if value.trim().is_empty() {
                report.error(PATH, format!("{what}: {field} is empty"));
            }
        }
        match clusters.get(&package.cluster) {
            None => report.error(PATH, format!("{what}: cluster {} is not a [[cluster]]", package.cluster)),
            Some(cluster) => {
                let folder = format!("{}/{}/", cluster.atlas, repo::LEARNING_DIR);
                let file = package.page.strip_prefix(&folder).and_then(|file| file.strip_suffix(".md"));
                let page_ok = file.and_then(|file| PACKAGE_STEM.captures(file)).is_some_and(|caps| caps[1] == *package.name);
                if !page_ok {
                    report.error(PATH, format!("{what}: page must be {folder}NN_{}.md", package.name));
                }
            }
        }
        if package.masked && !package.name.contains("Cust") {
            report.error(PATH, format!("{what}: masked = true, but the name has no Cust in place of the customer"));
        }
    }
}

// ---------------------------------------------------------------- glossary.toml

fn check_glossary(context: &Context, ids: &mut HashMap<String, String>, report: &mut Report) {
    const PATH: &str = repo::GLOSSARY_FILE;
    let Some(glossary) = &context.repo.glossary else { return };
    let mut seen = BTreeSet::new();
    for term in &glossary.terms {
        let what = format!("term {}", term.abbr);
        if !seen.insert(term.abbr.to_lowercase()) {
            report.error(PATH, format!("{what}: listed twice"));
        }
        for (field, value) in [("abbr", &term.abbr), ("meaning", &term.meaning), ("explain", &term.explain)] {
            if value.trim().is_empty() {
                report.error(PATH, format!("{what}: {field} is empty"));
            }
        }
        if !context.topics.contains_key(term.topic.as_str()) {
            report.error(PATH, format!("{what}: topic \"{}\" is not a topic id of roadmap.toml", term.topic));
        }
        if text::kebab(&term.abbr).is_empty() {
            report.error(PATH, format!("{what}: the card id needs a letter or digit in abbr"));
        } else {
            claim_id(&glossary_id(&term.abbr), PATH, ids, report);
        }
    }
}

// ---------------------------------------------------------------- topics

fn check_topic(context: &Context, topic: &TopicDir, ids: &mut HashMap<String, String>, report: &mut Report) {
    let mut note_ids = BTreeMap::new();
    for note in &topic.notes {
        let id = check_note(context, topic, note, ids, report).unwrap_or_else(|| note_id(topic.id(), &note.stem));
        note_ids.insert(note.stem.as_str(), id);
    }
    for doc in &topic.practice {
        match note_ids.get(doc.stem.as_str()) {
            None => report.error(
                &doc.path,
                format!("no note {}/{}/{}.md: a practice file has its note's file name", topic.meta.path, repo::LEARNING_DIR, doc.stem),
            ),
            Some(id) => check_practice(context, topic, id, doc, ids, report),
        }
    }
    check_assets(context, topic, report);
    for note in &topic.notes {
        let retired = note.meta.as_ref().is_some_and(|meta| meta.status == NoteStatus::Retired);
        if !retired && !topic.practice.iter().any(|doc| doc.stem == note.stem) {
            report.warning(
                &note.path,
                format!(
                    "no practice file {}/{}/{}.toml: every note has quiz items and flashcards",
                    topic.meta.path,
                    repo::PRACTICE_DIR,
                    note.stem
                ),
            );
        }
    }
}

/// Checks one note; returns its id when it has one.
fn check_note(context: &Context, topic: &TopicDir, note: &Note, ids: &mut HashMap<String, String>, report: &mut Report) -> Option<String> {
    let path = note.path.as_str();
    if !stem_ok(&note.stem, |name| context.is_package(name)) {
        report.error(path, "file name must be two digits, `_`, and lower-case words joined by `_` (01_compile_pipeline.md), or two digits, `_` and a package name for a package page");
    }
    let words = text::word_count(&note.body);
    if words > NOTE_WORD_LIMIT {
        report.warning(path, format!("{words} words; a note should stay within about {NOTE_WORD_LIMIT}"));
    }
    let meta = note.meta.as_ref()?;
    check_headings(note, meta.kind == NoteKind::Package, &meta.title, report);
    check_images(context, topic, note, report);
    let expected = note_id(topic.id(), &note.stem);
    if meta.id != expected {
        report.error(path, format!("id must be {expected} (topic id, -n-, file name in kebab case)"));
    }
    claim_id(&meta.id, path, ids, report);
    if meta.title.trim().is_empty() {
        report.error(path, "title is empty");
    }
    if meta.sources.spec.is_empty() && meta.sources.code.is_empty() && meta.sources.refs.is_empty() {
        report.error(path, "sources: a note cites at least one spec, code or ref source");
    }
    for spec in &meta.sources.spec {
        let what = format!("sources.spec {}", spec.document);
        if !RELEASE.is_match(&spec.release) {
            report.error(path, format!("{what}: release \"{}\" is not a release like \"R19-11\"", spec.release));
        }
        if !DOCUMENT.is_match(&spec.document) || spec.document.starts_with("AUTOSAR_") {
            report.error(path, format!("{what}: document is the file name without AUTOSAR_ / AUTOSAR_CP_ and .pdf, like SWS_OS"));
        } else if RELEASE.is_match(&spec.release)
            && let Some(Err(problem)) = context.local.spec_exists(&spec.release, &spec.document)
        {
            report.warning(path, format!("{what}: {problem}"));
        }
    }
    for code in &meta.sources.code {
        check_code_path(context, &code.package, &code.path, path, &format!("sources.code {}", code.path), report);
    }
    for reference in &meta.sources.refs {
        check_ref_title(&reference.title, path, "sources.ref", report);
        if let Some(url) = &reference.url
            && !WEB_URL.is_match(url)
        {
            report.error(path, format!("sources.ref {}: url \"{url}\" is not an https:// address", reference.title));
        }
    }
    for package in &meta.packages {
        if !context.is_package(package) {
            report.error(path, format!("packages: {package} is not a package of architecture.toml"));
        }
    }
    if meta.kind == NoteKind::Package {
        let page_of = context.packages.values().find(|package| package.page == note.path);
        if page_of.is_none() {
            report.error(path, "kind: package, but this file is not the page of a package in architecture.toml");
        }
    }
    if meta.status == NoteStatus::Reviewed && summary_missing(note) {
        report.warning(path, "a reviewed note has no Summary Section yet: write it from memory after practising");
    }
    Some(meta.id.clone())
}

/// A public source is named, and an AUTOSAR document is not passed off as
/// one: those are cited as `spec`, with their release.
fn check_ref_title(title: &str, path: &str, what: &str, report: &mut Report) {
    if title.trim().is_empty() {
        report.error(path, format!("{what}: title is empty"));
    } else if title.to_ascii_uppercase().contains("AUTOSAR") {
        report.error(path, format!("{what}: \"{title}\": an AUTOSAR document is cited as spec, with its release"));
    }
}

/// The images of a note: each one a file of `01_learning/assets/` beside
/// it, named `<NN_stem>-<name>.svg` (or .png, .gif). Images on the web are
/// not used: what the notes show is kept in the repo.
fn check_images(context: &Context, topic: &TopicDir, note: &Note, report: &mut Report) {
    let prose = text::strip_code(&note.body);
    for (index, line) in prose.lines().enumerate() {
        let number = note.body_line + index;
        // Code spans show text, not images.
        let line: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
        for caps in IMAGE.captures_iter(&line) {
            let Some(target) = caps.get(1).or_else(|| caps.get(2)).map(|target| target.as_str()) else { continue };
            let file = target.split(['#', '?']).next().unwrap_or_default();
            let file = file.strip_prefix("./").unwrap_or(file);
            let Some(name) = file.strip_prefix(&format!("{}/", repo::ASSETS_DIR)).filter(|name| !name.contains('/') && !name.is_empty())
            else {
                report.error(
                    &note.path,
                    format!(
                        "line {number}: image {target}: a note's images are its own files in {}/{}/, written assets/{}-<name>.svg",
                        repo::LEARNING_DIR,
                        repo::ASSETS_DIR,
                        note.stem
                    ),
                );
                continue;
            };
            let rel = format!("{}/{}/{}/{name}", topic.meta.path, repo::LEARNING_DIR, repo::ASSETS_DIR);
            if !exists_exact(&context.repo.root, &rel) {
                report.error(&note.path, format!("line {number}: image {target} does not exist ({rel})"));
                continue;
            }
            let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
            if !name.starts_with(&format!("{}-", note.stem)) || !ASSET_TYPES.contains(&extension.as_str()) {
                report
                    .warning(&note.path, format!("line {number}: image {target}: name it assets/{}-<name>.svg (or .png, .gif)", note.stem));
            }
        }
    }
}

/// The files of a topic's `01_learning/assets/`: images, not too big.
fn check_assets(context: &Context, topic: &TopicDir, report: &mut Report) {
    let dir = format!("{}/{}/{}", topic.meta.path, repo::LEARNING_DIR, repo::ASSETS_DIR);
    let Ok(entries) = std::fs::read_dir(context.repo.root.join(&dir)) else { return };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = format!("{dir}/{name}");
        let Ok(metadata) = entry.metadata() else { continue };
        if metadata.is_dir() {
            report.error(&rel, "assets/ holds image files only, no folders");
            continue;
        }
        let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
        if !name.starts_with('.') && !ASSET_TYPES.contains(&extension.as_str()) {
            report.warning(&rel, format!("not an image kb build copies ({})", ASSET_TYPES.join(", ")));
        }
        if metadata.len() > ASSET_SIZE_LIMIT {
            report.warning(
                &rel,
                format!("{:.1} MB, larger than 2 MB: make it smaller, or draw it as SVG", metadata.len() as f64 / 1_048_576.0),
            );
        }
    }
}

/// The fixed headings of a Cornell note: `# Cornell Notes`, `## Topic: <title>`,
/// then the `###` and `####` parts in order. Deeper headings go inside a part;
/// a package page has its `#####` headings in part 2.
fn check_headings(note: &Note, package: bool, title: &str, report: &mut Report) {
    let lines = text::markdown_lines(&note.body);
    let headings: Vec<(usize, usize, &str)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| match line {
            Line::Heading(level, text) => Some((note.body_line + index, *level, *text)),
            _ => None,
        })
        .collect();
    let first_part = headings.iter().position(|(_, level, _)| *level >= 3).unwrap_or(headings.len());
    let top: Vec<(usize, &str)> = headings[..first_part].iter().map(|(_, level, text)| (*level, *text)).collect();
    let topic_ok = matches!(top.as_slice(), [(1, HEADING_TITLE), (2, topic)] if topic.starts_with(TOPIC_PREFIX));
    if !topic_ok {
        report.error(
            &note.path,
            format!(
                "the note starts with `# {HEADING_TITLE}` and `## {TOPIC_PREFIX}<title>`, and no other heading before `### {HEADING_CUES}`"
            ),
        );
    } else if let [_, (_, topic)] = top.as_slice()
        && topic[TOPIC_PREFIX.len()..].trim() != title.trim()
    {
        report.warning(&note.path, "the `## Topic:` heading differs from the title in the front matter");
    }
    for (line, level, text) in &headings[first_part..] {
        if *level <= 2 {
            report.error(&note.path, format!("line {line}: level-{level} heading \"{text}\" after the Cue Column; parts are `###` and `####`, details `#####` and deeper"));
        }
    }
    let parts: Vec<String> = headings[first_part..]
        .iter()
        .filter(|(_, level, _)| matches!(level, 3 | 4))
        .map(|(_, level, text)| format!("{} {text}", "#".repeat(*level)))
        .collect();
    let full = expected_parts(true);
    let short = expected_parts(false);
    if parts != full && parts != short {
        report.error(
            &note.path,
            format!(
                "the parts must be, in order: {} (the Worked Example may be left out); found: {}",
                full.join(" · "),
                if parts.is_empty() { "none".to_string() } else { parts.join(" · ") }
            ),
        );
    }
    if package {
        let start = headings.iter().position(|(_, level, text)| *level == 4 && *text == PART_REFERENCE);
        let found: Vec<&str> = start
            .map(|start| {
                headings[start + 1..]
                    .iter()
                    .take_while(|(_, level, _)| *level > 4)
                    .filter(|(_, level, _)| *level == 5)
                    .map(|(_, _, text)| *text)
                    .collect()
            })
            .unwrap_or_default();
        if found != PACKAGE_HEADINGS {
            report.error(
                &note.path,
                format!(
                    "a package page has these `#####` headings in part 2, in order: {}; found: {}",
                    PACKAGE_HEADINGS.join(" · "),
                    if found.is_empty() { "none".to_string() } else { found.join(" · ") }
                ),
            );
        }
    }
}

/// The `###` and `####` headings of a note, with or without the Worked Example.
pub fn expected_parts(with_example: bool) -> Vec<String> {
    let mut parts = vec![
        format!("### {HEADING_CUES}"),
        format!("### {HEADING_NOTES}"),
        format!("#### {PART_ESSENCE}"),
        format!("#### {PART_REFERENCE}"),
    ];
    if with_example {
        parts.push(format!("#### {PART_EXAMPLE}"));
    }
    parts.push(format!("#### {PART_ELSEWHERE}"));
    parts.push(format!("### {HEADING_SUMMARY}"));
    parts
}

/// True when the Summary Section is empty or still the placeholder.
pub fn summary_missing(note: &Note) -> bool {
    let lines = text::markdown_lines(&note.body);
    let Some(start) = lines.iter().position(|line| *line == Line::Heading(3, HEADING_SUMMARY)) else { return true };
    let summary: String = note.body.lines().skip(start + 1).collect::<Vec<_>>().join("\n");
    let summary = summary.replace(SUMMARY_PLACEHOLDER, "");
    let without_comments = HTML_COMMENT.replace_all(&summary, "");
    without_comments.trim().is_empty()
}

// ---------------------------------------------------------------- practice

fn check_practice(
    context: &Context,
    topic: &TopicDir,
    note_id: &str,
    doc: &PracticeDoc,
    ids: &mut HashMap<String, String>,
    report: &mut Report,
) {
    let path = doc.path.as_str();
    let Some(file) = &doc.doc else { return };
    if file.note != note_id {
        report.error(path, format!("note must be {note_id}, the id of the note with the same file name"));
    }
    let prefix = format!("{}-q-", topic.id());
    for item in &file.items {
        let what = format!("item {}", item.id);
        match item.id.strip_prefix(&prefix) {
            Some(tail) if ID.is_match(tail) => {}
            _ => report.error(path, format!("{what}: id must be {prefix}… in lower-case letters, digits and `-`")),
        }
        claim_id(&item.id, path, ids, report);
        if item.prompt.trim().is_empty() {
            report.error(path, format!("{what}: prompt is empty"));
        }
        if let Some(part) = item.part
            && !(1..=4).contains(&part)
        {
            report.error(path, format!("{what}: part is the note part it practises, 1 to 4"));
        }
        if let Some(source) = &item.source {
            check_item_source(context, source, path, &what, report);
        }
        let topic_dir = context.repo.root.join(&topic.meta.path);
        check_item_fields(&topic_dir, item, path, &what, report);
    }
}

fn check_item_source(context: &Context, source: &ItemSource, path: &str, what: &str, report: &mut Report) {
    match (&source.spec, &source.code, &source.reference) {
        (Some(spec), None, None) => check_spec_ref(context, spec, path, &format!("{what}: source"), report),
        (None, Some(code), None) => {
            if source.section.is_some() {
                report.error(path, format!("{what}: source: section goes with spec or ref, not code"));
            }
            let package = code.split('/').next().unwrap_or_default();
            check_code_path(context, package, code, path, &format!("{what}: source"), report);
        }
        (None, None, Some(title)) => check_ref_title(title, path, &format!("{what}: source.ref"), report),
        _ => report.error(
            path,
            format!(
                "{what}: source is one of {{ spec = \"R19-11:SWS_OS\", section = \"7.3\" }}, {{ code = \"<package>/<path>\" }} or {{ ref = \"ISO C11 (N1570)\", section = \"6.7.3\" }}"
            ),
        ),
    }
}

fn check_item_fields(topic_dir: &Path, item: &Item, path: &str, what: &str, report: &mut Report) {
    let present = [
        ("options", item.options.is_some()),
        ("answer", item.answer.is_some()),
        ("answer_unit", item.answer_unit.is_some()),
        ("tolerance", item.tolerance.is_some()),
        ("abs_tolerance", item.abs_tolerance.is_some()),
        ("model_answer", item.model_answer.is_some()),
        ("rubric", item.rubric.is_some()),
        ("language", item.language.is_some()),
        ("answer_file", item.answer_file.is_some()),
        ("starter", item.starter.is_some()),
        ("test", item.test.is_some()),
        ("back", item.back.is_some()),
    ];
    let allowed: &[&str] = match item.kind {
        ItemType::Mcq => &["options", "answer"],
        ItemType::Numeric => &["answer", "answer_unit", "tolerance", "abs_tolerance"],
        ItemType::Written => &["model_answer", "rubric"],
        ItemType::Code => &["language", "answer_file", "starter", "test"],
        ItemType::Card => &["back"],
    };
    for (field, is_set) in present {
        if is_set && !allowed.contains(&field) {
            report.error(path, format!("{what}: `{field}` is not used by {} items", item.kind.name()));
        }
    }
    let missing = |field: &str, report: &mut Report| report.error(path, format!("{what}: {} items need `{field}`", item.kind.name()));
    let blank = |value: &Option<String>| value.as_deref().is_none_or(|text| text.trim().is_empty());

    match item.kind {
        ItemType::Mcq => {
            let Some(options) = &item.options else {
                return missing("options", report);
            };
            if !(2..=6).contains(&options.len()) {
                report.error(path, format!("{what}: an mcq has 2 to 6 options, not {}", options.len()));
            }
            let trimmed: Vec<&str> = options.iter().map(|option| option.trim()).collect();
            if trimmed.iter().any(|option| option.is_empty()) {
                report.error(path, format!("{what}: an option is empty"));
            }
            if trimmed.iter().collect::<BTreeSet<_>>().len() != trimmed.len() {
                report.error(path, format!("{what}: two options are the same"));
            }
            for option in options {
                if let Some(phrase) = BANNED_OPTIONS.iter().find(|phrase| text::contains_words(option, phrase)) {
                    report.error(path, format!("{what}: option \"{option}\" is an \"{phrase}\" option, which is not allowed"));
                }
            }
            match item.answer.as_ref().map(|answer| answer.as_integer()) {
                None => missing("answer", report),
                Some(Some(index)) if index >= 0 && (index as usize) < options.len() => {
                    let correct = text::visible_len(&options[index as usize]);
                    let longest_other = options
                        .iter()
                        .enumerate()
                        .filter(|(other, _)| *other != index as usize)
                        .map(|(_, option)| text::visible_len(option))
                        .max()
                        .unwrap_or(0);
                    if longest_other > 0 && correct as f64 > 1.5 * longest_other as f64 {
                        report.warning(path, format!("{what}: the correct option is much longer than the others, which gives it away"));
                    }
                }
                Some(_) => report
                    .error(path, format!("{what}: answer must be the index of an option, from 0 to {}", options.len().saturating_sub(1))),
            }
        }
        ItemType::Numeric => {
            let value = match &item.answer {
                None => return missing("answer", report),
                Some(toml::Value::Integer(value)) => *value as f64,
                Some(toml::Value::Float(value)) => *value,
                Some(_) => return report.error(path, format!("{what}: answer must be a number")),
            };
            if !value.is_finite() {
                report.error(path, format!("{what}: answer must be a finite number"));
            }
            if blank(&item.answer_unit) {
                missing("answer_unit", report);
            }
            if let Some(tolerance) = item.tolerance
                && !(tolerance > 0.0 && tolerance < 1.0)
            {
                report.error(path, format!("{what}: tolerance is relative and must be between 0 and 1 (0.02 = 2%)"));
            }
            if let Some(abs_tolerance) = item.abs_tolerance
                && !(abs_tolerance >= 0.0 && abs_tolerance.is_finite())
            {
                report.error(path, format!("{what}: abs_tolerance must be a number, 0 or more (0: exactly the answer)"));
            }
            if value == 0.0 && item.abs_tolerance.is_none() {
                report.error(
                    path,
                    format!("{what}: an answer of 0 needs abs_tolerance, since a relative tolerance of 0 accepts nothing else"),
                );
            }
        }
        ItemType::Written => {
            if blank(&item.model_answer) {
                missing("model_answer", report);
            }
            match &item.rubric {
                None => missing("rubric", report),
                Some(rubric) => {
                    if !(3..=6).contains(&rubric.len()) {
                        report.error(path, format!("{what}: a rubric has 3 to 6 points, not {}", rubric.len()));
                    }
                    if rubric.iter().any(|point| point.trim().is_empty()) {
                        report.error(path, format!("{what}: a rubric point is empty"));
                    }
                }
            }
        }
        ItemType::Code => {
            for (field, value) in [("language", &item.language), ("answer_file", &item.answer_file), ("test", &item.test)] {
                if blank(value) {
                    missing(field, report);
                }
            }
            if let Some(answer_file) = &item.answer_file
                && !answer_file.trim().is_empty()
                && !stays_inside(answer_file)
            {
                report.error(path, format!("{what}: answer_file must be a path inside the topic folder"));
            }
            if let Some(starter) = &item.starter
                && !(stays_inside(starter) && exists_exact(topic_dir, starter) && topic_dir.join(starter).is_file())
            {
                report.error(path, format!("{what}: starter \"{starter}\" does not exist in the topic folder"));
            }
        }
        ItemType::Card => {
            if blank(&item.back) {
                missing("back", report);
            }
        }
    }
}

// ---------------------------------------------------------------- every file

/// Every committed text file: forbidden words and secrets (errors), NFC;
/// Markdown in the areas: code fences longer than FENCE_LINE_LIMIT lines.
fn check_files(repo: &Repo, report: &mut Report) {
    let forbidden = repo.privacy.forbidden();
    // Files kb already read: NFC is reported for them on loading.
    let loaded: BTreeSet<&str> = repo
        .topics
        .iter()
        .flat_map(|topic| topic.notes.iter().map(|note| note.path.as_str()).chain(topic.practice.iter().map(|doc| doc.path.as_str())))
        .chain([repo::ROADMAP_FILE, repo::ARCHITECTURE_FILE, repo::GLOSSARY_FILE])
        .collect();
    for path in repo::committed_files(&repo.root) {
        let Some(raw) = repo::read_if_text(&repo.root, &path) else { continue };
        for (word, line) in text::names_in_lines(&raw, &forbidden) {
            report.error(
                &path,
                format!("line {line}: contains {}, a word listed in privacy.toml or KB_PRIVACY_NAMES", redacted(forbidden[word])),
            );
        }
        for (line, what) in text::secrets(&raw) {
            report.error(&path, format!("line {line}: looks like {what}; secrets never go into the repository"));
        }
        let markdown = path.ends_with(".md");
        if (markdown || path.ends_with(".toml")) && !loaded.contains(path.as_str()) && !text::is_nfc_text(&raw) {
            report.error(&path, "text is not in Unicode NFC form (accents stored as separate marks); re-save it as NFC");
        }
        let in_area = path.as_bytes().get(..3).is_some_and(|start| start[..2].iter().all(u8::is_ascii_digit) && start[2] == b'_');
        if markdown && in_area {
            // Mermaid diagrams may be long; they are scanned like any text above.
            for fence in text::fences(&raw).into_iter().filter(|fence| !fence.mermaid) {
                if fence.lines > FENCE_LINE_LIMIT {
                    report.warning(
                        &path,
                        format!(
                            "line {}: a code block of {} lines; examples are short and self-written (at most {FENCE_LINE_LIMIT} lines)",
                            fence.line, fence.lines
                        ),
                    );
                }
            }
        }
    }
}

/// A forbidden word as it may be shown in a log: its first letter and length.
pub fn redacted(word: &str) -> String {
    let first: String = word.chars().take(1).collect();
    format!("\"{first}…\" ({} characters)", word.chars().count())
}
