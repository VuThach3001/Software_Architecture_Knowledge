//! Reading the repo: the roadmap, the atlas, the glossary, and each topic's
//! notes and practice files. Files that cannot be read or parsed are
//! reported and left out; the rest is still loaded so every problem shows in
//! one run.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::de::DeserializeOwned;

use crate::diag::Report;
use crate::model::{ArchitectureFile, GlossaryFile, LocalFile, NoteMeta, Package, PracticeFile, PrivacyFile, RoadmapFile, Topic};
use crate::text;

pub const ROADMAP_FILE: &str = "roadmap.toml";
pub const ARCHITECTURE_FILE: &str = "architecture.toml";
pub const GLOSSARY_FILE: &str = "glossary.toml";
pub const PRIVACY_FILE: &str = "privacy.toml";
pub const LOCAL_FILE: &str = "local.toml";
pub const README_FILE: &str = "README.md";
pub const LEARNING_DIR: &str = "01_learning";
pub const EXAMPLE_DIR: &str = "02_example";
pub const RESOURCES_DIR: &str = "03_resources";
pub const PRACTICE_DIR: &str = "04_practice";
/// Images of the notes, inside `01_learning/`: `assets/<NN_stem>-<name>.svg`.
pub const ASSETS_DIR: &str = "assets";
/// The folders of a topic, besides the topics nested in it.
pub const TOPIC_DIRS: [&str; 4] = [LEARNING_DIR, EXAMPLE_DIR, RESOURCES_DIR, PRACTICE_DIR];

#[derive(Debug)]
pub struct Repo {
    pub root: PathBuf,
    pub roadmap: Option<RoadmapFile>,
    pub architecture: Option<ArchitectureFile>,
    pub glossary: Option<GlossaryFile>,
    /// The topics of roadmap.toml, in its order, with their files.
    pub topics: Vec<TopicDir>,
    pub privacy: PrivacyFile,
    /// The paths on this machine, when local.toml exists.
    pub local: Option<LocalFile>,
    /// Problems found while reading and parsing.
    pub report: Report,
}

#[derive(Debug)]
pub struct TopicDir {
    pub meta: Topic,
    /// Notes in `01_learning/`, by file name.
    pub notes: Vec<Note>,
    /// Practice files in `04_practice/`, by file name.
    pub practice: Vec<PracticeDoc>,
}

#[derive(Debug)]
pub struct Note {
    pub path: String,
    pub stem: String,
    /// None when the front matter is missing or cannot be parsed.
    pub meta: Option<NoteMeta>,
    /// The whole file, front matter included.
    pub raw: String,
    pub body: String,
    /// Line number of the first body line, for messages.
    pub body_line: usize,
}

#[derive(Debug)]
pub struct PracticeDoc {
    pub path: String,
    pub stem: String,
    pub doc: Option<PracticeFile>,
    /// The whole file, comments included.
    pub raw: String,
}

impl TopicDir {
    pub fn id(&self) -> &str {
        &self.meta.id
    }

    pub fn note(&self, stem: &str) -> Option<&Note> {
        self.notes.iter().find(|note| note.stem == stem)
    }
}

/// The nearest folder at or above `start` that holds roadmap.toml.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    start.ancestors().find(|dir| dir.join(ROADMAP_FILE).is_file()).map(Path::to_path_buf)
}

impl Repo {
    pub fn load(root: &Path) -> Repo {
        let mut report = Report::default();
        let roadmap = load_toml::<RoadmapFile>(root, ROADMAP_FILE, &mut report);
        let architecture = load_toml::<ArchitectureFile>(root, ARCHITECTURE_FILE, &mut report);
        let glossary = load_toml::<GlossaryFile>(root, GLOSSARY_FILE, &mut report);
        let privacy = if root.join(PRIVACY_FILE).is_file() {
            load_toml::<PrivacyFile>(root, PRIVACY_FILE, &mut report).unwrap_or_default()
        } else {
            PrivacyFile::default()
        };
        let local = if root.join(LOCAL_FILE).is_file() { load_toml::<LocalFile>(root, LOCAL_FILE, &mut report) } else { None };

        let mut topics = Vec::new();
        for meta in roadmap.iter().flat_map(|roadmap| &roadmap.topics) {
            let notes = files_in(root, &format!("{}/{LEARNING_DIR}", meta.path), "md", &mut report)
                .into_iter()
                .filter_map(|(stem, path)| read_text(root, &path, &mut report).map(|raw| load_note(stem, path, &raw, &mut report)))
                .collect();
            let practice = files_in(root, &format!("{}/{PRACTICE_DIR}", meta.path), "toml", &mut report)
                .into_iter()
                .filter_map(|(stem, path)| {
                    let raw = read_text(root, &path, &mut report)?;
                    let doc = parse_toml::<PracticeFile>(&raw, &path, &mut report);
                    Some(PracticeDoc { path, stem, doc, raw })
                })
                .collect();
            topics.push(TopicDir { meta: meta.clone(), notes, practice });
        }

        Repo { root: root.to_path_buf(), roadmap, architecture, glossary, topics, privacy, local, report }
    }

    pub fn topic(&self, id: &str) -> Option<&TopicDir> {
        self.topics.iter().find(|topic| topic.meta.id == id)
    }

    pub fn package(&self, name: &str) -> Option<&Package> {
        self.architecture.as_ref()?.packages.iter().find(|package| package.name == name)
    }

    /// Notes and practice files, counted.
    pub fn counts(&self) -> (usize, usize) {
        let notes = self.topics.iter().map(|topic| topic.notes.len()).sum();
        let items =
            self.topics.iter().flat_map(|topic| &topic.practice).filter_map(|doc| doc.doc.as_ref()).map(|doc| doc.items.len()).sum();
        (notes, items)
    }
}

fn load_toml<T: DeserializeOwned>(root: &Path, rel: &str, report: &mut Report) -> Option<T> {
    read_text(root, rel, report).and_then(|raw| parse_toml(&raw, rel, report))
}

fn load_note(stem: String, path: String, raw: &str, report: &mut Report) -> Note {
    match split_front_matter(raw) {
        None => {
            report.error(&path, "no front matter: the note must start with a line `---`, the fields, and another `---`");
            Note { path, stem, meta: None, raw: raw.to_string(), body: raw.to_string(), body_line: 1 }
        }
        Some((yaml, body, body_line)) => {
            let meta = match serde_yaml_ng::from_str::<NoteMeta>(yaml) {
                Ok(meta) => Some(meta),
                Err(error) => {
                    let line = error.location().map_or(1, |at| at.line() + 1);
                    let message = error.to_string();
                    let message = first_line(&message);
                    let message = message.find(" at line ").map_or(message, |at| &message[..at]);
                    report.error(&path, format!("line {line}: front matter: {message}"));
                    None
                }
            };
            Note { path, stem, meta, raw: raw.to_string(), body: body.to_string(), body_line }
        }
    }
}

/// Splits `---\n<yaml>\n---\n<body>`; returns the YAML, the body and the
/// line number the body starts on.
pub fn split_front_matter(raw: &str) -> Option<(&str, &str, usize)> {
    let mut lines = raw.split_inclusive('\n');
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let yaml_start = raw.find('\n')? + 1;
    let mut offset = yaml_start;
    for (line_number, line) in (2..).zip(lines) {
        if line.trim_end() == "---" {
            return Some((&raw[yaml_start..offset], &raw[offset + line.len()..], line_number + 1));
        }
        offset += line.len();
    }
    None
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or(text)
}

/// Reads a UTF-8 file; reports it when it is not UTF-8 or not NFC. A
/// byte-order mark is dropped.
pub fn read_text(root: &Path, rel: &str, report: &mut Report) -> Option<String> {
    let bytes = match fs::read(root.join(rel)) {
        Ok(bytes) => bytes,
        Err(error) => {
            report.error(rel, format!("cannot be read: {error}"));
            return None;
        }
    };
    let Ok(mut raw) = String::from_utf8(bytes) else {
        report.error(rel, "is not UTF-8 text");
        return None;
    };
    if raw.starts_with('\u{feff}') {
        raw.remove(0);
    }
    if !text::is_nfc_text(&raw) {
        report.error(rel, "text is not in Unicode NFC form (accents stored as separate marks); re-save it as NFC");
    }
    Some(raw)
}

pub fn parse_toml<T: DeserializeOwned>(raw: &str, rel: &str, report: &mut Report) -> Option<T> {
    match toml::from_str::<T>(raw) {
        Ok(value) => Some(value),
        Err(error) => {
            let line = error.span().map_or(1, |span| raw[..span.start.min(raw.len())].matches('\n').count() + 1);
            report.error(rel, format!("line {line}: {}", first_line(error.message())));
            None
        }
    }
}

/// `(stem, path from root)` of the files with this extension in a folder,
/// sorted. Any other file or folder there is reported, since it would be
/// neither checked nor published. Hidden files (`.gitkeep`) are skipped.
fn files_in(root: &Path, dir: &str, extension: &str, report: &mut Report) -> Vec<(String, String)> {
    let Ok(entries) = fs::read_dir(root.join(dir)) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let stem = name.strip_suffix(&format!(".{extension}"));
        match stem {
            Some(stem) if entry.path().is_file() => found.push((stem.to_string(), format!("{dir}/{name}"))),
            _ if name.starts_with('.') => {}
            // The notes' images: checked with the notes.
            _ if name == ASSETS_DIR && dir.ends_with(LEARNING_DIR) && entry.path().is_dir() => {}
            _ => report.warning(format!("{dir}/{name}"), format!("not a .{extension} file, so kb skips it")),
        }
    }
    found.sort();
    found
}

/// The folders directly inside `rel`, sorted, hidden ones left out.
pub fn subfolders(root: &Path, rel: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(rel)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

/// True when `rel` (with `/`) names an existing file or folder under `base`,
/// with every part spelled exactly, as on a case-sensitive file system.
pub fn exists_exact(base: &Path, rel: &str) -> bool {
    let path = Path::new(rel);
    if rel.is_empty() || rel.contains('\\') {
        return false;
    }
    let mut current = base.to_path_buf();
    for component in path.components() {
        let Component::Normal(part) = component else {
            return false;
        };
        let Ok(entries) = fs::read_dir(&current) else {
            return false;
        };
        if !entries.filter_map(Result::ok).any(|entry| entry.file_name() == part) {
            return false;
        }
        current.push(part);
    }
    true
}

/// Folders that are never part of the repository's content.
const SKIPPED_DIRS: [&str; 6] = [".git", "target", "node_modules", "site/book", "site/src", "tools/kb/target"];

/// The repository's files, with `/`, sorted: what git tracks or would add
/// (`git ls-files --cached --others --exclude-standard`), or, outside a git
/// work tree, every file but build output. privacy.toml and local.toml are
/// never among them.
pub fn committed_files(root: &Path) -> Vec<String> {
    let listed = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| {
            String::from_utf8_lossy(&output.stdout).split('\0').filter(|path| !path.is_empty()).map(String::from).collect::<Vec<_>>()
        });
    let mut files = match listed {
        Some(files) => files.into_iter().filter(|path| root.join(path).is_file()).collect(),
        None => {
            let mut files = Vec::new();
            walk_files(root, "", &mut files);
            files
        }
    };
    files.retain(|path| path != PRIVACY_FILE && path != LOCAL_FILE);
    files.sort();
    files
}

fn walk_files(root: &Path, rel: &str, files: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join(rel)) else { return };
    for entry in entries.filter_map(Result::ok) {
        let Ok(name) = entry.file_name().into_string() else { continue };
        let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if entry.path().is_dir() {
            if !SKIPPED_DIRS.contains(&path.as_str()) && !SKIPPED_DIRS.contains(&name.as_str()) {
                walk_files(root, &path, files);
            }
        } else {
            files.push(path);
        }
    }
}

/// The file as text, when it is UTF-8 without NUL bytes and at most 8 MB:
/// pictures and other binary files are left out.
pub fn read_if_text(root: &Path, rel: &str) -> Option<String> {
    let path = root.join(rel);
    if fs::metadata(&path).ok()?.len() > 8 * 1024 * 1024 {
        return None;
    }
    let mut text = String::from_utf8(fs::read(&path).ok()?).ok()?;
    if text.contains('\0') {
        return None;
    }
    if text.starts_with('\u{feff}') {
        text.remove(0);
    }
    Some(text)
}

/// The folder a path is in: "a/b/c" → "a/b", "a" → "".
pub fn parent_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter() {
        let raw = "---\nid: x\ntitle: T\n---\n\n## A\n";
        let (yaml, body, line) = split_front_matter(raw).unwrap();
        assert_eq!(yaml, "id: x\ntitle: T\n");
        assert_eq!(body, "\n## A\n");
        assert_eq!(line, 5);
        assert!(split_front_matter("---\r\nid: x\r\n---\r\nbody").is_some());
        assert!(split_front_matter("# Title\n---\n").is_none());
        assert!(split_front_matter("---\nid: x\n").is_none());
    }

    #[test]
    fn exact_paths() {
        let dir = crate::testdir::TestDir::new();
        dir.write("02_example/Main.c", "x");
        assert!(exists_exact(dir.path(), "02_example/Main.c"));
        assert!(exists_exact(dir.path(), "02_example"));
        assert!(!exists_exact(dir.path(), "02_example/main.c"), "case matters");
        assert!(!exists_exact(dir.path(), "02_example/../02_example/Main.c"));
        assert!(!exists_exact(dir.path(), "/etc/passwd"));
        assert!(!exists_exact(dir.path(), ""));
        assert_eq!(parent_of("a/b/c"), "a/b");
        assert_eq!(parent_of("a"), "");
    }
}
