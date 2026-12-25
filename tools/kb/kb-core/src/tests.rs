//! Tests on a small repo written into a temporary folder, plus a test that
//! every example in docs/FORMAT.md parses.

use crate::check::{check, id_prefix_problem};
use crate::diag::{Report, Severity};
use crate::model::{ArchitectureFile, GlossaryFile, LocalFile, NoteMeta, PracticeFile, RoadmapFile};
use crate::repo::{Repo, split_front_matter};
use crate::scaffold::{NewNote, new_note};
use crate::testdir::TestDir;
use crate::{index, practice, stats};

const ATLAS: &str = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services";
const MAKE: &str = "02_Software/05_Build-System/02_Make-CMake";

const ROADMAP: &str = r#"[site]
title = "Test"
spec_release = "R19-11"
spec_fallback = "R4.2.2"

[[zone]]
id = "software"
title = "Software"

[[zone]]
id = "advanced"
title = "Advanced Topics"

[[folder]]
path = "02_Software"
title = "Software"

[[folder]]
path = "02_Software/05_Build-System"
title = "Build System"

[[folder]]
path = "05_Advanced-Topics"
title = "Advanced Topics"

[[folder]]
path = "05_Advanced-Topics/03_ECU-Software-Architecture"
title = "ECU Software Architecture"

[[folder]]
path = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas"
title = "Package Atlas"

[[topic]]
id = "make-cmake"
path = "02_Software/05_Build-System/02_Make-CMake"
title = "Make / CMake"
group = "Build System"
zone = "software"
priority = "required"
link = true
added = false
planned = ["01_dependency_driven_builds", "02_generated_file_lists"]
spec = ["R19-11:SWS_BSWGeneral"]
packages = ["NeoOs"]

[[topic]]
id = "cmake"
path = "02_Software/05_Build-System/02_Make-CMake/02_Cmake"
title = "CMake"
group = "Make / CMake"
zone = "software"
priority = "optional"
link = false
added = false

[[topic]]
id = "atlas-system-services"
path = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services"
title = "System Services"
group = "Package Atlas"
zone = "advanced"
priority = "recommended"
link = true
added = true
planned = ["07_NeoOs"]
packages = ["NeoOs"]
"#;

const ARCHITECTURE: &str = r#"[[cluster]]
id = 15
title = "System Services"
layer = "services"
atlas = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services"

[[package]]
name = "NeoOs"
cluster = 15
title = "Operating System"
purpose = "The OS and what sits around it."
page = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md"
autosar = ["Os"]
files = { c = 2, h = 3 }
modules = 2

[[package]]
name = "NeoSwSACust"
cluster = 15
title = "Shared software"
purpose = "Shared application software (to verify)."
page = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/01_learning/08_NeoSwSACust.md"
masked = true
"#;

const GLOSSARY: &str = r#"[[term]]
abbr = "OS"
meaning = "Operating System"
explain = "Schedules tasks and interrupts."
topic = "atlas-system-services"
"#;

const NOTE: &str = r#"---
id: make-cmake-n-01-dependency-driven-builds
title: Dependency-driven builds
kind: concept
packages: [NeoOs]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1" }
  code:
    - { package: NeoOs, path: "NeoOs/Os" }
status: reviewed
---

# Cornell Notes

## Topic: Dependency-driven builds

### Cue Column
- What decides whether a target is rebuilt?

### Notes Section

#### 1. Essence
A target is rebuilt when a prerequisite is newer.

#### 2. In the Reference Package
File groups instead of makefiles.

#### 4. Elsewhere
Ninja does the same.

### Summary Section
Rebuild what changed, and what depends on it.
"#;

const PRACTICE: &str = r#"note = "make-cmake-n-01-dependency-driven-builds"

[[item]]
id = "make-cmake-q-0001"
type = "mcq"
status = "reviewed"
part = 1
prompt = "When is a target rebuilt?"
options = ["When a prerequisite is newer", "Whenever make is run again", "Only after a clean build"]
answer = 0
source = { spec = "R19-11:SWS_BSWGeneral", section = "7.1" }

[[item]]
id = "make-cmake-q-0002"
type = "card"
status = "reviewed"
prompt = "What replaces makefiles in the reference package?"
back = "Generated file groups and option files."
source = { code = "NeoOs/Os" }

[[item]]
id = "make-cmake-q-0003"
type = "numeric"
status = "draft"
prompt = "How many KiB is 0x400 bytes?"
answer = 1
answer_unit = "KiB"
abs_tolerance = 0
"#;

fn package_page() -> String {
    let mut page = String::from(
        "---\nid: atlas-system-services-n-07-neoos\ntitle: NeoOs\nkind: package\npackages: [NeoOs]\nsources:\n  code:\n    - { package: NeoOs, path: \"NeoOs\" }\nstatus: draft\n---\n\n# Cornell Notes\n\n## Topic: NeoOs\n\n### Cue Column\n- Where is the kernel?\n\n### Notes Section\n\n#### 1. Essence\nA static kernel.\n\n#### 2. In the Reference Package\n",
    );
    for heading in crate::check::PACKAGE_HEADINGS {
        page.push_str(&format!("\n##### {heading}\nText.\n"));
    }
    page.push_str(
        "\n#### 4. Elsewhere\nOther kernels.\n\n### Summary Section\n(I write this part myself, from memory, after practising.)\n",
    );
    page
}

/// A small repo that passes `kb check` with nothing to report.
fn fixture() -> TestDir {
    let dir = TestDir::new();
    dir.write("roadmap.toml", ROADMAP);
    dir.write("architecture.toml", ARCHITECTURE);
    dir.write("glossary.toml", GLOSSARY);
    let cmake = format!("{MAKE}/02_Cmake");
    for folder in [
        "02_Software",
        "02_Software/05_Build-System",
        "05_Advanced-Topics",
        "05_Advanced-Topics/03_ECU-Software-Architecture",
        "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas",
        MAKE,
        cmake.as_str(),
        ATLAS,
    ] {
        dir.write(&format!("{folder}/README.md"), "# A folder\n");
    }
    dir.write(&format!("{MAKE}/01_learning/01_dependency_driven_builds.md"), NOTE);
    dir.write(&format!("{MAKE}/04_practice/01_dependency_driven_builds.toml"), PRACTICE);
    dir.write(&format!("{MAKE}/02_example/.gitkeep"), "");
    dir.write(&format!("{ATLAS}/01_learning/07_NeoOs.md"), &package_page());
    dir.write(&format!("{ATLAS}/04_practice/07_NeoOs.toml"), "note = \"atlas-system-services-n-07-neoos\"\n");
    write_readme(&dir);
    dir
}

/// The root README with an up-to-date index.
fn write_readme(dir: &TestDir) {
    let roadmap: RoadmapFile = toml::from_str(&std::fs::read_to_string(dir.path().join("roadmap.toml")).unwrap()).unwrap();
    let readme = format!("# Test\n\n{}\n{}\n{}\n\nfooter\n", index::START, index::render(&roadmap).join("\n"), index::END);
    dir.write("README.md", &readme);
}

fn read(dir: &TestDir, rel: &str) -> String {
    std::fs::read_to_string(dir.path().join(rel)).unwrap()
}

fn edit(dir: &TestDir, rel: &str, from: &str, to: &str) {
    let text = read(dir, rel);
    assert!(text.contains(from), "{rel} has no {from:?}");
    dir.write(rel, &text.replacen(from, to, 1));
}

fn run(dir: &TestDir) -> Report {
    check(&Repo::load(dir.path()))
}

fn dump(report: &Report) -> String {
    report.items.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")
}

/// True when the report has a problem of this severity whose path and
/// message contain the given parts.
fn has(report: &Report, severity: Severity, path: &str, message: &str) -> bool {
    report.items.iter().any(|item| item.severity == severity && item.path.contains(path) && item.message.contains(message))
}

#[track_caller]
fn assert_error(report: &Report, path: &str, message: &str) {
    assert!(has(report, Severity::Error, path, message), "no error {message:?} in {path}; found:\n{}", dump(report));
}

#[track_caller]
fn assert_warning(report: &Report, path: &str, message: &str) {
    assert!(has(report, Severity::Warning, path, message), "no warning {message:?} in {path}; found:\n{}", dump(report));
}

// ---------------------------------------------------------------- the fixture

#[test]
fn a_good_repo_has_nothing_to_report() {
    let dir = fixture();
    let report = run(&dir);
    assert!(report.items.is_empty(), "found:\n{}", dump(&report));
}

#[test]
fn every_example_in_format_md_parses() {
    let format = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/FORMAT.md")).unwrap();
    let mut blocks = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in format.lines() {
        match line.strip_prefix("```") {
            Some(language) => match current.take() {
                Some(block) => blocks.push(block),
                None => current = Some((language.trim().to_string(), String::new())),
            },
            None => {
                if let Some((_, text)) = current.as_mut() {
                    text.push_str(line);
                    text.push('\n');
                }
            }
        }
    }
    let mut parsed = 0;
    for (language, text) in &blocks {
        match language.as_str() {
            "toml" if text.contains("[[topic]]") => {
                let _: RoadmapFile = toml::from_str(text).unwrap();
            }
            "toml" if text.contains("[[package]]") => {
                let _: ArchitectureFile = toml::from_str(text).unwrap();
            }
            "toml" if text.contains("[[term]]") => {
                let _: GlossaryFile = toml::from_str(text).unwrap();
            }
            "toml" if text.contains("[[item]]") => {
                let file: PracticeFile = toml::from_str(text).unwrap();
                assert!(file.items.len() >= 4, "one item per type");
            }
            "toml" if text.contains("[paths]") => {
                let _: LocalFile = toml::from_str(text).unwrap();
            }
            "toml" if text.contains("[mask]") => {
                let _: crate::model::PrivacyFile = toml::from_str(text).unwrap();
            }
            "markdown" => {
                let (yaml, _, _) = split_front_matter(text).unwrap();
                serde_yaml_ng::from_str::<NoteMeta>(yaml).unwrap();
            }
            _ => continue,
        }
        parsed += 1;
    }
    assert!(parsed >= 7, "{parsed} examples parsed");
}

// ---------------------------------------------------------------- roadmap and folders

#[test]
fn roadmap_rules() {
    let dir = fixture();
    edit(&dir, "roadmap.toml", "zone = \"advanced\"", "zone = \"nowhere\"");
    edit(&dir, "roadmap.toml", "packages = [\"NeoOs\"]", "packages = [\"Nope\"]");
    edit(&dir, "roadmap.toml", "planned = [\"07_NeoOs\"]", "planned = [\"7_neoos\"]");
    edit(&dir, "roadmap.toml", "spec = [\"R19-11:SWS_BSWGeneral\"]", "spec = [\"SWS_BSWGeneral\"]");
    edit(&dir, "roadmap.toml", "group = \"Make / CMake\"", "group = \"Build\"");
    edit(&dir, "roadmap.toml", "spec_fallback = \"R4.2.2\"", "spec_fallback = \"4.2.2\"\nextra = 1");
    let report = run(&dir);
    assert_error(&report, "roadmap.toml", "unknown field `extra`");
    edit(&dir, "roadmap.toml", "\nextra = 1", "");
    let report = run(&dir);
    assert_error(&report, "roadmap.toml", "site.spec_fallback");
    assert_error(&report, "roadmap.toml", "zone \"nowhere\" is not a declared [[zone]]");
    assert_error(&report, "roadmap.toml", "package Nope is not a package");
    assert_error(&report, "roadmap.toml", "planned \"7_neoos\"");
    assert_error(&report, "roadmap.toml", "\"SWS_BSWGeneral\" is not a release and a document");
    assert_warning(&report, "roadmap.toml", "group \"Build\" is not the title of its parent folder");
}

#[test]
fn topic_id_prefixes() {
    assert_eq!(id_prefix_problem("02_Software/19_AUTOSAR/01_Layered-Architecture", "ar-layered"), None);
    assert!(id_prefix_problem("02_Software/19_AUTOSAR/01_Layered-Architecture", "layered").is_some());
    assert_eq!(
        id_prefix_problem("05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/01_Mode-Management", "ecu-bsw-mode"),
        None
    );
    assert_eq!(id_prefix_problem(ATLAS, "atlas-system-services"), None);
    assert!(id_prefix_problem(ATLAS, "system-services").is_some());
    assert!(id_prefix_problem(MAKE, "ecu-make").is_some(), "the prefixes are kept for their folders");
    assert_eq!(id_prefix_problem(MAKE, "make-cmake"), None);
}

#[test]
fn folders_follow_the_roadmap() {
    let dir = fixture();
    dir.write("02_Software/99_Stray/README.md", "# Stray\n");
    dir.write(&format!("{MAKE}/05_extra/x.md"), "x\n");
    dir.write("07_New-Area/README.md", "# New\n");
    std::fs::remove_file(dir.path().join(MAKE).join("02_Cmake/README.md")).unwrap();
    edit(&dir, "roadmap.toml", "path = \"02_Software/05_Build-System\"", "path = \"02_Software/05_build-system\"");
    let report = run(&dir);
    assert_error(&report, "02_Software/99_Stray", "neither a [[folder]] nor a [[topic]]");
    assert_error(&report, &format!("{MAKE}/05_extra"), "a folder inside a topic is one of");
    assert_error(&report, "07_New-Area", "no [[folder]] entry");
    assert_error(&report, &format!("{MAKE}/02_Cmake/README.md"), "every folder has a README.md");
    assert_error(&report, "roadmap.toml", "folder 02_Software/05_build-system: the folder does not exist");
}

#[test]
fn the_index_lists_nested_topics_and_is_kept_up_to_date() {
    let dir = fixture();
    let roadmap: RoadmapFile = toml::from_str(ROADMAP).unwrap();
    let lines = index::render(&roadmap);
    assert!(lines.contains(&"## 02 — Software".to_string()));
    assert!(lines.contains(&"### [Build System](02_Software/05_Build-System/)".to_string()));
    assert!(lines.contains(&"- 🟨 🔗 [Make / CMake](02_Software/05_Build-System/02_Make-CMake/)".to_string()));
    assert!(lines.contains(&"  - ⬜ [CMake](02_Software/05_Build-System/02_Make-CMake/02_Cmake/)".to_string()), "{lines:#?}");
    assert!(lines.contains(
        &"  - 🟧 🔗 ✚ [System Services](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)".to_string()
    ));
    edit(&dir, "roadmap.toml", "title = \"CMake\"", "title = \"CMake (generators)\"");
    let report = run(&dir);
    assert_warning(&report, "README.md", "out of date");
    assert!(index::update("# no markers\n", &roadmap).is_err());
}

// ---------------------------------------------------------------- notes

#[test]
fn note_rules() {
    let dir = fixture();
    let note = format!("{MAKE}/01_learning/01_dependency_driven_builds.md");
    edit(&dir, &note, "id: make-cmake-n-01-dependency-driven-builds", "id: make-cmake-n-01-builds");
    edit(&dir, &note, "#### 4. Elsewhere", "## Elsewhere");
    edit(&dir, &note, "    - { package: NeoOs, path: \"NeoOs/Os\" }", "    - { package: Nope, path: \"../Os\" }");
    edit(&dir, &note, "status: reviewed", "status: reviewed\nowner: me");
    let report = run(&dir);
    assert_error(&report, &note, "unknown field `owner`");
    edit(&dir, &note, "\nowner: me", "");
    let report = run(&dir);
    assert_error(&report, &note, "id must be make-cmake-n-01-dependency-driven-builds");
    assert_error(&report, &note, "level-2 heading \"Elsewhere\" after the Cue Column");
    assert_error(&report, &note, "the parts must be, in order");
    assert_error(&report, &note, "package Nope is not a package");
    assert_error(&report, &note, "must be a relative path inside the reference package");

    let page = format!("{ATLAS}/01_learning/07_NeoOs.md");
    edit(&dir, &page, "##### Scheduling\n", "##### Timing\n");
    edit(&dir, &page, "# Cornell Notes\n\n", "");
    dir.write(&format!("{MAKE}/01_learning/1-bad.md"), NOTE);
    let report = run(&dir);
    assert_error(&report, &page, "a package page has these `#####` headings");
    assert_error(&report, &page, "starts with `# Cornell Notes`");
    assert_error(&report, "1-bad.md", "file name must be two digits");
    assert_error(&report, "1-bad.md", "id must be make-cmake-n-1-bad");
    assert_warning(&report, "1-bad.md", "no practice file");
}

#[test]
fn public_sources() {
    let dir = fixture();
    let note = format!("{MAKE}/01_learning/01_dependency_driven_builds.md");
    let practice = format!("{MAKE}/04_practice/01_dependency_driven_builds.toml");
    let spec = "  spec:\n    - { release: R19-11, document: SWS_BSWGeneral, section: \"7.1\" }\n";
    let code = "  code:\n    - { package: NeoOs, path: \"NeoOs/Os\" }\n";
    edit(
        &dir,
        &note,
        spec,
        "  ref:\n    - { title: GNU make manual, section: \"2.3\", url: \"https://www.gnu.org/software/make/manual/\" }\n",
    );
    edit(&dir, &note, code, "");
    edit(&dir, &practice, "{ code = \"NeoOs/Os\" }", "{ ref = \"GNU make manual\", section = \"2.3\" }");
    let report = run(&dir);
    assert!(report.items.is_empty(), "a public source is enough; found:\n{}", dump(&report));

    edit(&dir, &note, "https://www.gnu.org", "http://www.gnu.org");
    edit(&dir, &practice, "{ ref = \"GNU make manual\"", "{ code = \"NeoOs/Os\", ref = \"GNU make manual\"");
    let report = run(&dir);
    assert_error(&report, &note, "is not an https:// address");
    assert_error(&report, &practice, "source is one of");

    edit(&dir, &note, "title: GNU make manual", "title: AUTOSAR SWS_OS");
    edit(&dir, &practice, "code = \"NeoOs/Os\", ref = \"GNU make manual\"", "ref = \" \"");
    let report = run(&dir);
    assert_error(&report, &note, "an AUTOSAR document is cited as spec");
    assert_error(&report, &practice, "source.ref: title is empty");

    edit(&dir, &note, "    - { title: AUTOSAR SWS_OS, section: \"2.3\", url: \"http://www.gnu.org/software/make/manual/\" }\n", "    []\n");
    assert_error(&run(&dir), &note, "at least one spec, code or ref source");
}

#[test]
fn note_warnings() {
    let dir = fixture();
    let note = format!("{MAKE}/01_learning/01_dependency_driven_builds.md");
    edit(&dir, &note, "Rebuild what changed, and what depends on it.", "(I write this part myself, from memory, after practising.)");
    let words = "word ".repeat(1600);
    edit(&dir, &note, "Ninja does the same.", &format!("Ninja does the same. {words}\n\n```c\n{}```", "int x;\n".repeat(16)));
    edit(&dir, &note, "## Topic: Dependency-driven builds", "## Topic: Builds");
    let report = run(&dir);
    assert_warning(&report, &note, "a reviewed note has no Summary Section yet");
    assert_warning(&report, &note, "words; a note should stay within about 1500");
    assert_warning(&report, &note, "a code block of 16 lines");
    assert_warning(&report, &note, "differs from the title");
    assert_eq!(report.errors(), 0, "{}", dump(&report));
}

#[test]
fn diagrams_and_images() {
    let dir = fixture();
    let note = format!("{MAKE}/01_learning/01_dependency_driven_builds.md");
    let assets = format!("{MAKE}/01_learning/assets");
    let diagram = format!("```mermaid\nflowchart LR\n{}```", "  a --> b\n".repeat(20));
    let images = "![The build graph](assets/01_dependency_driven_builds-graph.svg)\n\n\
                  <img src=\"assets/01_dependency_driven_builds-gone.svg\" alt=\"Missing\">\n\n\
                  ![Badly named](assets/graph.png)\n\n![Elsewhere](../03_resources/figure.png)\n\n\
                  `![in code](nowhere.png)` is code.\n";
    edit(&dir, &note, "Ninja does the same.", &format!("Ninja does the same.\n\n{diagram}\n\n{images}"));
    dir.write(
        &format!("{assets}/01_dependency_driven_builds-graph.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"><text>Secretco</text></svg>\n",
    );
    dir.write(&format!("{assets}/graph.png"), &"x".repeat(2 * 1024 * 1024 + 1));
    dir.write(&format!("{assets}/notes.txt"), "not an image\n");
    dir.write("privacy.toml", "names = [\"Secretco\"]\n");
    let report = run(&dir);
    let text = dump(&report);
    assert!(!text.contains("a code block of"), "a Mermaid diagram may be long: {text}");
    assert!(!text.contains("so kb skips it"), "assets/ is a folder of 01_learning: {text}");
    assert_error(&report, &note, "image assets/01_dependency_driven_builds-gone.svg does not exist");
    assert_warning(&report, &note, "image assets/graph.png: name it assets/01_dependency_driven_builds-<name>.svg");
    assert_error(&report, &note, "image ../03_resources/figure.png: a note's images are its own files in 01_learning/assets/");
    assert_warning(&report, &format!("{assets}/graph.png"), "larger than 2 MB");
    assert_warning(&report, &format!("{assets}/notes.txt"), "not an image kb build copies");
    assert_error(&report, &format!("{assets}/01_dependency_driven_builds-graph.svg"), "contains \"S…\" (8 characters)");
    assert!(!text.contains("nowhere.png") && !text.contains("Secretco"), "{text}");
    assert_eq!(report.errors(), 3, "{text}");
}

#[test]
fn text_must_be_nfc() {
    let dir = fixture();
    let readme = format!("{MAKE}/README.md");
    dir.write(&readme, "# Cafe\u{301}\n");
    let note = format!("{MAKE}/01_learning/01_dependency_driven_builds.md");
    edit(&dir, &note, "Ninja does the same.", "Ninja does the same, cafe\u{301}.");
    let report = run(&dir);
    assert_error(&report, &readme, "not in Unicode NFC");
    assert_error(&report, &note, "not in Unicode NFC");
}

// ---------------------------------------------------------------- practice

#[test]
fn practice_rules() {
    let dir = fixture();
    let file = format!("{MAKE}/04_practice/01_dependency_driven_builds.toml");
    let extra = r#"
[[item]]
id = "make-cmake-q-0004"
type = "mcq"
status = "draft"
part = 5
prompt = "Which?"
options = ["One", "All of the above"]
answer = 2
back = "no"

[[item]]
id = "make-cmake-q-0005"
type = "card"
status = "draft"
prompt = "Front"
source = { code = "Nope/x", section = "1" }

[[item]]
id = "cmake-q-0006"
type = "numeric"
status = "draft"
prompt = "Zero?"
answer = 0
answer_unit = "V"
source = { spec = "R19-11:SWS_OS", code = "NeoOs" }

[[item]]
id = "make-cmake-q-0001"
type = "written"
status = "draft"
prompt = "Explain."
model_answer = "Because."
rubric = ["One", "Two"]
"#;
    let text = read(&dir, &file);
    dir.write(&file, &format!("{text}{extra}"));
    dir.write(&format!("{MAKE}/04_practice/09_orphan.toml"), "note = \"make-cmake-n-09-orphan\"\n");
    let report = run(&dir);
    assert_error(&report, &file, "item make-cmake-q-0004: part is the note part it practises");
    assert_error(&report, &file, "is an \"all of the above\" option");
    assert_error(&report, &file, "answer must be the index of an option, from 0 to 1");
    assert_error(&report, &file, "`back` is not used by mcq items");
    assert_error(&report, &file, "item make-cmake-q-0005: card items need `back`");
    assert_error(&report, &file, "section goes with spec or ref, not code");
    assert_error(&report, &file, "package Nope is not a package");
    assert_error(&report, &file, "id must be make-cmake-q-");
    assert_error(&report, &file, "an answer of 0 needs abs_tolerance");
    assert_error(&report, &file, "source is one of");
    assert_error(&report, &file, "id make-cmake-q-0001 is also used in");
    assert_error(&report, &file, "a rubric has 3 to 6 points, not 2");
    assert_error(&report, "09_orphan.toml", "a practice file has its note's file name");

    edit(&dir, &file, "note = \"make-cmake-n-01-dependency-driven-builds\"", "note = \"make-cmake-n-01-other\"");
    let report = run(&dir);
    assert_error(&report, &file, "note must be make-cmake-n-01-dependency-driven-builds");
}

// ---------------------------------------------------------------- atlas and glossary

#[test]
fn architecture_and_glossary_rules() {
    let dir = fixture();
    edit(&dir, "architecture.toml", "name = \"NeoSwSACust\"", "name = \"NeoSwSA\"");
    edit(&dir, "architecture.toml", "cluster = 15\ntitle = \"Shared software\"", "cluster = 16\ntitle = \"Shared software\"");
    edit(&dir, "architecture.toml", "01_learning/07_NeoOs.md", "07_NeoOs.md");
    let glossary = format!(
        "{GLOSSARY}\n[[term]]\nabbr = \"os\"\nmeaning = \"m\"\nexplain = \"e\"\ntopic = \"nowhere\"\n\n[[term]]\nabbr = \"A/B\"\nmeaning = \"m\"\nexplain = \"e\"\ntopic = \"cmake\"\n\n[[term]]\nabbr = \"A-B\"\nmeaning = \"m\"\nexplain = \"\"\ntopic = \"cmake\"\n"
    );
    dir.write("glossary.toml", &glossary);
    let report = run(&dir);
    assert_error(&report, "architecture.toml", "package NeoSwSA: masked = true, but the name has no Cust");
    assert_error(&report, "architecture.toml", "package NeoSwSA: cluster 16 is not a [[cluster]]");
    assert_error(&report, "architecture.toml", "package NeoOs: page must be");
    assert_error(&report, &format!("{ATLAS}/01_learning/07_NeoOs.md"), "not the page of a package");
    assert_error(&report, "glossary.toml", "term os: listed twice");
    assert_error(&report, "glossary.toml", "topic \"nowhere\" is not a topic id");
    assert_error(&report, "glossary.toml", "id glossary-a-b is also used in");
    assert_error(&report, "glossary.toml", "term A-B: explain is empty");
}

// ---------------------------------------------------------------- privacy

#[test]
fn forbidden_words_and_secrets() {
    let dir = fixture();
    dir.write("privacy.toml", "names = [\"Zorblax\"]\n\n[mask]\nQuux = \"Cust\"\n");
    dir.write(&format!("{MAKE}/02_example/notes.txt"), "built for zorblax\nand QUUX_Secu\n");
    let token = format!("ghp_{}", "x7Y".repeat(12));
    edit(
        &dir,
        &format!("{MAKE}/01_learning/01_dependency_driven_builds.md"),
        "Ninja does the same.",
        &format!("Ninja does the same. {token}"),
    );
    let report = run(&dir);
    let example = format!("{MAKE}/02_example/notes.txt");
    assert_error(&report, &example, "line 1: contains \"Z…\" (7 characters)");
    assert_error(&report, &example, "line 2: contains \"Q…\" (4 characters)");
    assert_error(&report, "01_dependency_driven_builds.md", "looks like a GitHub token");
    assert!(!report.items.iter().any(|item| item.path == "privacy.toml"), "privacy.toml is never scanned");
    assert!(!dump(&report).to_lowercase().contains("zorblax"), "a forbidden word is never printed");
}

// ---------------------------------------------------------------- local sources

#[test]
fn local_sources_are_looked_up() {
    let dir = fixture();
    let outside = TestDir::new();
    outside.write("specs/R19-11/AUTOSAR_CP_SWS_BSWGeneral.pdf", "");
    // The real folders have other names; privacy.toml maps them (invented words).
    outside.write("package/RealOs/Os/x.c", "");
    outside.write("package/RealSwSAQuux/Mod/y.c", "");
    let base = outside.path().display().to_string().replace('\\', "/");
    dir.write("local.toml", &format!("[paths]\nreference_package = \"{base}/package\"\nautosar_specs = \"{base}/specs\"\n"));
    dir.write("privacy.toml", "[mask]\nQuux = \"Cust\"\n\n[rename]\nRealOs = \"NeoOs\"\nRealSwSA = \"NeoSwSA\"\n");
    let note = format!("{MAKE}/01_learning/01_dependency_driven_builds.md");
    edit(
        &dir,
        &note,
        "    - { package: NeoOs, path: \"NeoOs/Os\" }",
        "    - { package: NeoOs, path: \"NeoOs/Os\" }\n    - { package: NeoSwSACust, path: \"NeoSwSACust/Mod\" }",
    );
    let report = run(&dir);
    assert!(report.items.is_empty(), "found:\n{}", dump(&report));

    edit(&dir, &note, "document: SWS_BSWGeneral", "document: SWS_Missing");
    edit(&dir, &note, "path: \"NeoSwSACust/Mod\"", "path: \"NeoSwSACust/Gone\"");
    edit(&dir, "roadmap.toml", "spec = [\"R19-11:SWS_BSWGeneral\"]", "spec = [\"R20-11:SWS_BSWGeneral\"]");
    let report = run(&dir);
    assert_warning(&report, &note, "SWS_Missing is not in the R19-11 folder");
    assert_warning(&report, &note, "path \"NeoSwSACust/Gone\" does not exist in the reference package");
    assert_warning(&report, "roadmap.toml", "release R20-11 is not a folder of the AUTOSAR library");
}

// ---------------------------------------------------------------- kb new

#[test]
fn a_new_note_passes_the_check() {
    let dir = fixture();
    let repo = Repo::load(dir.path());
    let created =
        new_note(&repo, &NewNote { topic: "make-cmake", stem: "02_generated_file_lists", title: None, kind: None, spec: &[], code: &[] })
            .unwrap();
    assert_eq!(created.len(), 2);
    let note = read(&dir, &format!("{MAKE}/01_learning/02_generated_file_lists.md"));
    assert!(note.contains("title: \"Generated file lists\""), "{note}");
    assert!(note.contains("{ release: \"R19-11\", document: \"SWS_BSWGeneral\" }"), "the topic's spec by default: {note}");
    assert!(note.contains("{ package: \"NeoOs\", path: \"NeoOs\" }"), "the topic's packages by default: {note}");

    let spec = ["R4.2.2:SWS_OS:7.3".to_string()];
    let code = ["NeoOs/neo_OsShell".to_string()];
    let page = NewNote {
        topic: "atlas-system-services",
        stem: "08_NeoSwSACust",
        title: Some("Shared \"software\""),
        kind: None,
        spec: &spec,
        code: &code,
    };
    new_note(&repo, &page).unwrap();
    let text = read(&dir, &format!("{ATLAS}/01_learning/08_NeoSwSACust.md"));
    assert!(text.contains("kind: package"), "a package page is kind: package");
    assert!(text.contains("packages: [\"NeoSwSACust\", \"NeoOs\"]"), "{text}");
    assert!(text.contains("section: \"7.3\""));

    let report = run(&dir);
    assert_eq!(report.errors(), 0, "{}", dump(&report));
    assert_eq!(report.warnings(), 0, "{}", dump(&report));

    let repo = Repo::load(dir.path());
    let again =
        new_note(&repo, &NewNote { topic: "make-cmake", stem: "02_generated_file_lists", title: None, kind: None, spec: &[], code: &[] });
    assert!(again.unwrap_err().contains("already"));
    assert!(new_note(&repo, &NewNote { topic: "nowhere", stem: "01_x", title: None, kind: None, spec: &[], code: &[] }).is_err());
    assert!(new_note(&repo, &NewNote { topic: "cmake", stem: "1_x", title: None, kind: None, spec: &[], code: &[] }).is_err());
    let none = new_note(&repo, &NewNote { topic: "cmake", stem: "01_targets", title: None, kind: None, spec: &[], code: &[] });
    assert!(none.unwrap_err().contains("give --spec or --code"), "cmake lists no spec or packages");
    let bad_kind =
        new_note(&repo, &NewNote { topic: "cmake", stem: "01_targets", title: None, kind: Some("package"), spec: &spec, code: &[] });
    assert!(bad_kind.unwrap_err().contains("cannot be kind: package"));
}

// ---------------------------------------------------------------- practice and stats

#[test]
fn practice_has_reviewed_items_and_glossary_cards() {
    let dir = fixture();
    let repo = Repo::load(dir.path());
    let items = practice::items(&repo);
    let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["make-cmake-q-0001", "make-cmake-q-0002", "glossary-os"], "drafts stay out");
    assert_eq!(items[1].kind, kb_sched::Kind::Card);
    assert_eq!(items[2].unit, "glossary");
    let units: Vec<String> = practice::units(&items).into_iter().map(|unit| unit.code).collect();
    assert_eq!(units, ["make-cmake", "glossary"]);
    let plan = kb_sched::plan(&kb_sched::Input {
        today: "2026-12-19".into(),
        units: practice::units(&items),
        items,
        events: vec![],
        config: kb_sched::Config::default(),
    })
    .unwrap();
    assert_eq!(plan.new, 3);
    assert_eq!(plan.minutes, 2.0, "an MCQ and two cards");
    assert_eq!(practice::civil_date(0), "1970-01-01");
    assert_eq!(practice::civil_date(1_766_102_400), "2025-12-19");
}

#[test]
fn stats_count_by_status_and_type() {
    let dir = fixture();
    let repo = Repo::load(dir.path());
    let all = stats::stats(&repo);
    let ids: Vec<&str> = all.iter().map(|topic| topic.id.as_str()).collect();
    assert_eq!(ids, ["make-cmake", "atlas-system-services"], "cmake has nothing yet");
    assert_eq!(all[0].planned, 1, "02_generated_file_lists is still planned");
    let table = stats::to_markdown(&all, 1);
    assert!(table.contains("| make-cmake | 1 | 1 | 0 | 2 | 1 | 0 | 1 | 0 | 0 | 0 | 1 |"), "{table}");
    assert!(table.contains("Glossary: 1 terms"));
}
