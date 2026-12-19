//! `kb new`: start a Cornell note and its practice file, both drafts that
//! pass `kb check`. Existing files are never overwritten.

use std::fs;
use std::path::{Path, PathBuf};

use crate::check::{
    HEADING_CUES, HEADING_NOTES, HEADING_SUMMARY, HEADING_TITLE, PACKAGE_HEADINGS, PART_ELSEWHERE, PART_ESSENCE, PART_EXAMPLE,
    PART_REFERENCE, SUMMARY_PLACEHOLDER, TOPIC_PREFIX, note_id, split_spec, stays_inside, stem_ok,
};
use crate::model::NoteKind;
use crate::repo::{LEARNING_DIR, PRACTICE_DIR, Repo};

/// A TOML string literal.
fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// A YAML string in double quotes.
fn yaml_quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn write_new(path: &Path, content: &str) -> Result<(), String> {
    if path.exists() {
        return Err(format!("{} already exists; nothing was changed", path.display()));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub struct NewNote<'a> {
    /// A topic id of roadmap.toml, e.g. `compilers-gcc`.
    pub topic: &'a str,
    /// `NN_snake_case`, or `NN_<package>` for a package page.
    pub stem: &'a str,
    pub title: Option<&'a str>,
    /// concept, package, flow, tool or recipe; by default package for a
    /// package page, else concept.
    pub kind: Option<&'a str>,
    /// `R19-11:SWS_OS` or `R19-11:SWS_OS:7.3` (with a section).
    pub spec: &'a [String],
    /// `<package>/<path>` inside the reference package, or just `<package>`.
    pub code: &'a [String],
}

struct Spec {
    release: String,
    document: String,
    section: Option<String>,
}

struct Code {
    package: String,
    path: String,
}

fn parse_kind(kind: &str) -> Result<NoteKind, String> {
    Ok(match kind {
        "concept" => NoteKind::Concept,
        "package" => NoteKind::Package,
        "flow" => NoteKind::Flow,
        "tool" => NoteKind::Tool,
        "recipe" => NoteKind::Recipe,
        other => return Err(format!("kind \"{other}\" is not one of concept, package, flow, tool, recipe")),
    })
}

fn parse_spec(text: &str) -> Result<Spec, String> {
    let mut parts = text.splitn(3, ':');
    let release = parts.next().unwrap_or_default();
    let document = parts.next().unwrap_or_default();
    let section = parts.next().map(str::trim).filter(|section| !section.is_empty()).map(String::from);
    let reference = format!("{release}:{document}");
    split_spec(&reference)
        .ok_or_else(|| format!("spec \"{text}\" is not a release, a document and maybe a section, like R19-11:SWS_OS:7.3"))?;
    Ok(Spec { release: release.to_string(), document: document.to_string(), section })
}

/// A title from a file name: `01_compile_pipeline` → "Compile pipeline".
fn title_from(stem: &str) -> String {
    let words = stem.get(3..).unwrap_or(stem).replace('_', " ");
    let mut chars = words.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// Creates `01_learning/<stem>.md` and `04_practice/<stem>.toml` in the
/// topic's folder, as drafts. Sources default to the topic's `spec` and
/// `packages` in roadmap.toml (and the package itself for a package page).
pub fn new_note(repo: &Repo, new: &NewNote) -> Result<Vec<PathBuf>, String> {
    let topic = repo.topic(new.topic).ok_or_else(|| format!("no topic with id {} in roadmap.toml", new.topic))?;
    if !stem_ok(new.stem, |name| repo.package(name).is_some()) {
        return Err(format!("\"{}\" is not a note file name like 01_compile_pipeline, or 07_<package> for a package page", new.stem));
    }
    let page_of = repo
        .architecture
        .iter()
        .flat_map(|file| &file.packages)
        .find(|package| package.page == format!("{}/{LEARNING_DIR}/{}.md", topic.meta.path, new.stem));
    let kind = match new.kind {
        Some(kind) => parse_kind(kind)?,
        None if page_of.is_some() => NoteKind::Package,
        None => NoteKind::Concept,
    };
    if kind == NoteKind::Package && page_of.is_none() {
        return Err(format!("{} is not the page of a package in architecture.toml, so it cannot be kind: package", new.stem));
    }

    let mut specs = new.spec.iter().map(String::as_str).map(parse_spec).collect::<Result<Vec<_>, _>>()?;
    let mut codes = Vec::new();
    for code in new.code {
        let package = code.split('/').next().unwrap_or_default();
        if repo.package(package).is_none() {
            return Err(format!("code \"{code}\": {package} is not a package of architecture.toml"));
        }
        if !stays_inside(code) {
            return Err(format!("code \"{code}\" is not a relative path inside the reference package"));
        }
        codes.push(Code { package: package.to_string(), path: code.clone() });
    }
    if specs.is_empty() && codes.is_empty() {
        for spec in &topic.meta.spec {
            specs.push(parse_spec(spec)?);
        }
        let packages = page_of.map(|package| &package.name).into_iter().chain(&topic.meta.packages);
        for package in packages {
            if !codes.iter().any(|code: &Code| &code.package == package) {
                codes.push(Code { package: package.clone(), path: package.clone() });
            }
        }
    }
    if specs.is_empty() && codes.is_empty() {
        return Err(format!(
            "topic {} lists no spec or packages to cite: give --spec or --code (a note cites at least one source)",
            topic.meta.id
        ));
    }

    let id = note_id(&topic.meta.id, new.stem);
    let title = new.title.map_or_else(|| title_from(new.stem), String::from);
    let mut packages: Vec<&str> = page_of.map(|package| package.name.as_str()).into_iter().collect();
    for code in &codes {
        if !packages.contains(&code.package.as_str()) {
            packages.push(&code.package);
        }
    }

    let mut note = format!("---\nid: {id}\ntitle: {}\nkind: {}\n", yaml_quoted(&title), kind.name());
    if !packages.is_empty() {
        note.push_str(&format!("packages: [{}]\n", packages.iter().map(|name| yaml_quoted(name)).collect::<Vec<_>>().join(", ")));
    }
    note.push_str("sources:\n");
    if !specs.is_empty() {
        note.push_str("  spec:\n");
        for spec in &specs {
            let section = spec.section.as_deref().map(|section| format!(", section: {}", yaml_quoted(section))).unwrap_or_default();
            note.push_str(&format!(
                "    - {{ release: {}, document: {}{section} }}\n",
                yaml_quoted(&spec.release),
                yaml_quoted(&spec.document)
            ));
        }
    }
    if !codes.is_empty() {
        note.push_str("  code:\n");
        for code in &codes {
            note.push_str(&format!("    - {{ package: {}, path: {} }}\n", yaml_quoted(&code.package), yaml_quoted(&code.path)));
        }
    }
    note.push_str("status: draft\n---\n\n");
    note.push_str(&format!("# {HEADING_TITLE}\n\n## {TOPIC_PREFIX}{title}\n\n### {HEADING_CUES}\n- \n\n### {HEADING_NOTES}\n\n"));
    note.push_str(&format!("#### {PART_ESSENCE}\n\n\n#### {PART_REFERENCE}\n\n"));
    if kind == NoteKind::Package {
        for heading in PACKAGE_HEADINGS {
            note.push_str(&format!("##### {heading}\n\n\n"));
        }
    }
    note.push_str(&format!("#### {PART_EXAMPLE}\n\n\n#### {PART_ELSEWHERE}\n\n\n### {HEADING_SUMMARY}\n{SUMMARY_PLACEHOLDER}\n"));

    let prefix = format!("{}-q-", topic.meta.id);
    let practice = format!(
        "note = {}\n\n# Add items below, as drafts; see docs/FORMAT.md. One example per type:\n#\n# [[item]]\n# id = \"{prefix}0001\"\n# type = \"mcq\"            # mcq, numeric, written, code or card\n# status = \"draft\"\n# part = 1                 # the note part it practises, 1 to 4\n# prompt = \"\"\n# options = [\"\", \"\", \"\", \"\"]\n# answer = 0               # index of the correct option, from 0\n#\n# card:    back = \"\"\n# numeric: answer = 256, answer_unit = \"KiB\", tolerance = 0.02\n# written: model_answer = \"\"\"…\"\"\", rubric = [\"\", \"\", \"\"]\n# code:    language = \"c\", answer_file = \"answer.c\", test = \"…\"\n",
        quoted(&id)
    );

    let dir = repo.root.join(&topic.meta.path);
    let note_path = dir.join(LEARNING_DIR).join(format!("{}.md", new.stem));
    let practice_path = dir.join(PRACTICE_DIR).join(format!("{}.toml", new.stem));
    if note_path.exists() || practice_path.exists() {
        return Err(format!("{} already has a note or practice file named {}; nothing was changed", topic.meta.path, new.stem));
    }
    write_new(&note_path, &note)?;
    write_new(&practice_path, &practice)?;
    Ok(vec![note_path, practice_path])
}
