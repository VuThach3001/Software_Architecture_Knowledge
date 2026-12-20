//! `kb scan`: file counts and module folders of each package, read from the
//! reference package on this machine (local.toml), written into
//! architecture.toml. Only counts are written; a Neo or masked package name
//! is looked up with its real name (privacy.toml `[rename]` and `[mask]`),
//! and every name printed is renamed and masked. It never runs in CI: there is no reference package
//! there.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::PrivacyFile;
use crate::repo::{ARCHITECTURE_FILE, Repo};
use crate::text;

/// What a scan found for one package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts {
    pub files: BTreeMap<String, u32>,
    pub modules: u32,
}

#[derive(Debug, Default)]
pub struct Scan {
    /// Package name (as in architecture.toml) → its counts.
    pub found: BTreeMap<String, Counts>,
    /// Packages of architecture.toml with no folder in the reference package.
    pub missing: Vec<String>,
    /// Folders of the reference package that are not packages here, masked.
    pub unlisted: Vec<String>,
    /// architecture.toml with the new counts.
    pub updated: String,
    /// Packages whose counts changed.
    pub changed: Vec<String>,
}

/// The kind of a file, by its extension. An extension renamed in
/// privacy.toml `[rename]` is counted under its Neo name.
fn file_kind(name: &str, privacy: &PrivacyFile) -> String {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    if let Some(kind) = privacy.renamed_kind(&extension) {
        return kind;
    }
    match extension.as_str() {
        "c" => "c",
        "h" => "h",
        "arxml" => "arxml",
        "xml" => "xml",
        "s" => "asm",
        "java" => "java",
        "ftl" | "xpt" => "tpl",
        "inv" => "inv",
        _ => "other",
    }
    .to_string()
}

/// Counts the files of a package folder by kind (hidden folders left out)
/// and its module folders (the folders directly inside it).
pub fn count(dir: &Path, privacy: &PrivacyFile) -> Counts {
    let mut counts = Counts::default();
    walk(dir, privacy, &mut counts.files);
    counts.modules = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().is_dir() && !entry.file_name().to_string_lossy().starts_with('.'))
                .count() as u32
        })
        .unwrap_or(0);
    counts
}

fn walk(dir: &Path, privacy: &PrivacyFile, files: &mut BTreeMap<String, u32>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            if !name.starts_with('.') {
                walk(&path, privacy, files);
            }
        } else {
            *files.entry(file_kind(&name, privacy)).or_default() += 1;
        }
    }
}

/// A folder name as it may be shown: Neo names and masks put in, and a name
/// that still holds a forbidden word left out.
fn shown(name: &str, privacy: &PrivacyFile, forbidden: &[&str]) -> String {
    let shown = privacy.shown(name);
    if forbidden.iter().any(|word| text::contains_words(&shown, word) || shown.to_lowercase().contains(&word.to_lowercase())) {
        "(a folder whose name holds a forbidden word)".to_string()
    } else {
        shown
    }
}

/// Scans the reference package; returns what was found and the new
/// architecture.toml text. Writes nothing.
pub fn scan(repo: &Repo) -> Result<Scan, String> {
    let root = repo
        .local
        .as_ref()
        .and_then(|local| local.paths.reference_package.as_ref())
        .map(PathBuf::from)
        .ok_or("kb scan needs local.toml with [paths] reference_package (see local.example.toml)")?;
    if !root.is_dir() {
        return Err(format!("reference_package of local.toml is not a folder: {}", root.display()));
    }
    let architecture = repo.architecture.as_ref().ok_or("architecture.toml could not be read; run kb check")?;
    let raw = fs::read_to_string(repo.root.join(ARCHITECTURE_FILE)).map_err(|error| format!("cannot read {ARCHITECTURE_FILE}: {error}"))?;
    let forbidden = repo.privacy.forbidden();
    let mut scan = Scan::default();
    let mut real_folders = Vec::new();
    for package in &architecture.packages {
        let folder = repo.privacy.real_candidates(&package.name).into_iter().find(|name| root.join(name).is_dir());
        match folder {
            Some(folder) => {
                let counts = count(&root.join(&folder), &repo.privacy);
                let old = Counts { files: package.files.clone().unwrap_or_default(), modules: package.modules.unwrap_or(0) };
                if old != counts {
                    scan.changed.push(package.name.clone());
                }
                scan.found.insert(package.name.clone(), counts);
                real_folders.push(folder);
            }
            None => scan.missing.push(package.name.clone()),
        }
    }
    if let Ok(entries) = fs::read_dir(&root) {
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| !name.starts_with(['_', '.']) && name != "workspace" && !real_folders.contains(name))
            .collect();
        names.sort();
        scan.unlisted = names.iter().map(|name| shown(name, &repo.privacy, &forbidden)).collect();
    }
    scan.updated = rewrite(&raw, &scan.found);
    Ok(scan)
}

/// architecture.toml with `files` and `modules` of each scanned package
/// replaced, or added at the end of its `[[package]]` block. Comments and
/// every other line stay as they are.
pub fn rewrite(raw: &str, found: &BTreeMap<String, Counts>) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if lines[index].trim() != "[[package]]" {
            out.push(lines[index].to_string());
            index += 1;
            continue;
        }
        // The block: up to the next table header.
        let mut end = index + 1;
        while end < lines.len() && !lines[end].trim_start().starts_with('[') {
            end += 1;
        }
        let block = &lines[index..end];
        let name = block.iter().find_map(|line| {
            let value = line.trim().strip_prefix("name")?.trim_start().strip_prefix('=')?.trim();
            toml::from_str::<toml::Value>(&format!("v = {value}")).ok()?.get("v")?.as_str().map(String::from)
        });
        let Some(counts) = name.and_then(|name| found.get(&name)) else {
            out.extend(block.iter().map(|line| line.to_string()));
            index = end;
            continue;
        };
        let files_line =
            format!("files = {{ {} }}", counts.files.iter().map(|(kind, n)| format!("{kind} = {n}")).collect::<Vec<_>>().join(", "));
        let modules_line = format!("modules = {}", counts.modules);
        let key = |line: &str, key: &str| line.trim_start().strip_prefix(key).is_some_and(|rest| rest.trim_start().starts_with('='));
        let mut kept: Vec<String> = Vec::new();
        let (mut files_done, mut modules_done) = (false, false);
        for line in block {
            if key(line, "files") {
                kept.push(files_line.clone());
                files_done = true;
            } else if key(line, "modules") {
                kept.push(modules_line.clone());
                modules_done = true;
            } else {
                kept.push(line.to_string());
            }
        }
        // New lines go before the blank lines and comments that end the block.
        let mut at = kept.len();
        while at > 1 && (kept[at - 1].trim().is_empty() || kept[at - 1].trim_start().starts_with('#')) {
            at -= 1;
        }
        if !modules_done {
            kept.insert(at, modules_line);
        }
        if !files_done {
            kept.insert(at, files_line);
        }
        out.extend(kept);
        index = end;
    }
    let mut text = out.join("\n");
    if raw.ends_with('\n') {
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_renames_and_masks() {
        // Invented words only: "Real…"/"abc_"/"qux" stand for names of the reference package.
        let privacy = PrivacyFile {
            names: vec!["ProjectQ".to_string()],
            mask: BTreeMap::from([("Zed".to_string(), "Cust".to_string())]),
            rename: BTreeMap::from([
                ("RealOs".to_string(), "NeoOs".to_string()),
                ("RealPkg".to_string(), "NeoPkg".to_string()),
                ("abc_".to_string(), "neo_".to_string()),
                ("qux".to_string(), "NEOQUX".to_string()),
            ]),
        };
        let dir = crate::testdir::TestDir::new();
        dir.write("Pkg/ModA/src/a.c", "");
        dir.write("Pkg/ModA/src/a.h", "");
        dir.write("Pkg/ModB/b.ARXML", "");
        dir.write("Pkg/ModB/x.ftl", "");
        dir.write("Pkg/ModB/y.QUX", "");
        dir.write("Pkg/.git/config", "");
        dir.write("Pkg/readme.txt", "");
        let counts = count(&dir.path().join("Pkg"), &privacy);
        assert_eq!(counts.modules, 2, "hidden folders are no modules");
        let files: Vec<(&str, u32)> = counts.files.iter().map(|(kind, n)| (kind.as_str(), *n)).collect();
        assert_eq!(files, [("arxml", 1), ("c", 1), ("h", 1), ("neoqux", 1), ("other", 1), ("tpl", 1)]);
        let plain = count(&dir.path().join("Pkg"), &PrivacyFile::default());
        assert_eq!(plain.files.get("other"), Some(&2), "without the rename the extension is just another file");

        assert_eq!(privacy.real_candidates("NeoOs"), ["NeoOs", "RealOs"]);
        assert!(privacy.real_candidates("NeoPkgCust_Secu").contains(&"RealPkgZed_Secu".to_string()), "a Neo name and a mask together");
        assert!(privacy.real_candidates("NeoOs/Os/neo_OsShell").contains(&"RealOs/Os/abc_OsShell".to_string()));
        assert_eq!(privacy.real_candidates("ComCust_Secu"), ["ComCust_Secu", "ComZed_Secu"], "a mask alone still works");
        assert_eq!(shown("ComZed", &privacy, &[]), "ComCust");
        assert_eq!(shown("RealPkgZed_Secu", &privacy, &[]), "NeoPkgCust_Secu");
        assert_eq!(shown("RealOs", &privacy, &privacy.forbidden()), "NeoOs");
        assert_eq!(shown("ProjectQ", &privacy, &privacy.forbidden()), "(a folder whose name holds a forbidden word)");
        let forbidden = privacy.forbidden();
        for word in ["ProjectQ", "Zed", "RealOs", "RealPkg", "abc", "qux"] {
            assert!(forbidden.contains(&word), "{word} is forbidden: {forbidden:?}");
        }
        assert!(crate::text::contains_words("see abc_OsShell", "abc"), "a renamed prefix is found in a name");
    }

    #[test]
    fn rewrites_only_the_counts() {
        let raw = "# atlas\n\n[[cluster]]\nid = 1\n\n[[package]]\nname = \"A\"\ncluster = 1\nfiles = { c = 1 }\nmodules = 1\n\n[[package]]\nname = \"B\"\ncluster = 1\n# note\n\n[[package]]\nname = \"C\"\n";
        let found = BTreeMap::from([
            ("A".to_string(), Counts { files: BTreeMap::from([("c".to_string(), 3), ("h".to_string(), 4)]), modules: 2 }),
            ("B".to_string(), Counts { files: BTreeMap::from([("xml".to_string(), 1)]), modules: 1 }),
        ]);
        let updated = rewrite(raw, &found);
        assert_eq!(
            updated,
            "# atlas\n\n[[cluster]]\nid = 1\n\n[[package]]\nname = \"A\"\ncluster = 1\nfiles = { c = 3, h = 4 }\nmodules = 2\n\n[[package]]\nname = \"B\"\ncluster = 1\nfiles = { xml = 1 }\nmodules = 1\n# note\n\n[[package]]\nname = \"C\"\n"
        );
    }
}
