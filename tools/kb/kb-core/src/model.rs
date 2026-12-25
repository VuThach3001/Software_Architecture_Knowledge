//! The file formats of docs/FORMAT.md as Rust types. Every struct refuses
//! unknown keys, so a misspelt field is reported instead of ignored.

use std::collections::BTreeMap;

use serde::Deserialize;

// ---------------------------------------------------------------- roadmap.toml

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadmapFile {
    pub site: SiteInfo,
    #[serde(default, rename = "zone")]
    pub zones: Vec<Zone>,
    #[serde(default, rename = "folder")]
    pub folders: Vec<Folder>,
    #[serde(default, rename = "topic")]
    pub topics: Vec<Topic>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteInfo {
    pub title: String,
    pub spec_release: String,
    pub spec_fallback: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub id: String,
    pub title: String,
}

/// A group folder: it lists its children.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    pub path: String,
    pub title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Required,
    Recommended,
    Optional,
}

impl Priority {
    pub fn name(self) -> &'static str {
        match self {
            Priority::Required => "required",
            Priority::Recommended => "recommended",
            Priority::Optional => "optional",
        }
    }

    /// The square of the roadmap picture's colour.
    pub fn mark(self) -> &'static str {
        match self {
            Priority::Required => "🟨",
            Priority::Recommended => "🟧",
            Priority::Optional => "⬜",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub id: String,
    pub path: String,
    pub title: String,
    pub group: String,
    pub zone: String,
    pub priority: Priority,
    /// Linked to the reference package: it has notes about it.
    pub link: bool,
    /// Not part of the original roadmap.
    pub added: bool,
    #[serde(default)]
    pub planned: Vec<String>,
    /// "R19-11:SWS_OS": a release and a document.
    #[serde(default)]
    pub spec: Vec<String>,
    #[serde(default)]
    pub packages: Vec<String>,
}

// ---------------------------------------------------------------- architecture.toml

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureFile {
    #[serde(default, rename = "cluster")]
    pub clusters: Vec<Cluster>,
    #[serde(default, rename = "package")]
    pub packages: Vec<Package>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layer {
    Application,
    DeviceEncapsulation,
    Services,
    EcuAbstraction,
    Mcal,
    ComplexDriver,
    Rte,
    Library,
    Configuration,
    Customer,
    Simulation,
    Workspace,
}

impl Layer {
    pub fn name(self) -> &'static str {
        match self {
            Layer::Application => "application",
            Layer::DeviceEncapsulation => "device-encapsulation",
            Layer::Services => "services",
            Layer::EcuAbstraction => "ecu-abstraction",
            Layer::Mcal => "mcal",
            Layer::ComplexDriver => "complex-driver",
            Layer::Rte => "rte",
            Layer::Library => "library",
            Layer::Configuration => "configuration",
            Layer::Customer => "customer",
            Layer::Simulation => "simulation",
            Layer::Workspace => "workspace",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cluster {
    pub id: u32,
    pub title: String,
    pub layer: Layer,
    /// The atlas topic folder of the cluster.
    pub atlas: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub name: String,
    pub cluster: u32,
    pub title: String,
    pub purpose: String,
    /// The package page, a note in the cluster's atlas topic.
    pub page: String,
    #[serde(default)]
    pub autosar: Vec<String>,
    /// File counts by kind, written by kb scan.
    pub files: Option<BTreeMap<String, u32>>,
    /// Module folders, written by kb scan.
    pub modules: Option<u32>,
    /// The name was masked (customer suffix → Cust).
    #[serde(default)]
    pub masked: bool,
}

// ---------------------------------------------------------------- glossary.toml

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlossaryFile {
    #[serde(default, rename = "term")]
    pub terms: Vec<Term>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub abbr: String,
    pub meaning: String,
    pub explain: String,
    /// A topic id.
    pub topic: String,
}

// ---------------------------------------------------------------- notes

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteKind {
    Concept,
    Package,
    Flow,
    Tool,
    Recipe,
}

impl NoteKind {
    pub fn name(self) -> &'static str {
        match self {
            NoteKind::Concept => "concept",
            NoteKind::Package => "package",
            NoteKind::Flow => "flow",
            NoteKind::Tool => "tool",
            NoteKind::Recipe => "recipe",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteStatus {
    Draft,
    Reviewed,
    Retired,
}

impl NoteStatus {
    pub fn name(self) -> &'static str {
        match self {
            NoteStatus::Draft => "draft",
            NoteStatus::Reviewed => "reviewed",
            NoteStatus::Retired => "retired",
        }
    }
}

/// An AUTOSAR document: `release` is a folder of the specification library,
/// `document` the file name without `AUTOSAR_` / `AUTOSAR_CP_` and `.pdf`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecSource {
    pub release: String,
    pub document: String,
    pub section: Option<String>,
}

/// A place in the reference package: `path` is relative to its root.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeSource {
    pub package: String,
    pub path: String,
    #[serde(default)]
    pub symbols: Vec<String>,
}

/// A public document that is neither AUTOSAR nor the reference package: a
/// language standard, POSIX, a tool's manual. `title` names it with its edition.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefSource {
    pub title: String,
    pub section: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    #[serde(default)]
    pub spec: Vec<SpecSource>,
    #[serde(default)]
    pub code: Vec<CodeSource>,
    #[serde(default, rename = "ref")]
    pub refs: Vec<RefSource>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteMeta {
    pub id: String,
    pub title: String,
    pub kind: NoteKind,
    #[serde(default)]
    pub packages: Vec<String>,
    pub sources: Sources,
    pub status: NoteStatus,
    #[serde(default)]
    pub tags: Vec<String>,
}

// ---------------------------------------------------------------- practice

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemType {
    Mcq,
    Numeric,
    Written,
    Code,
    Card,
}

impl ItemType {
    pub const ALL: [ItemType; 5] = [ItemType::Mcq, ItemType::Numeric, ItemType::Written, ItemType::Code, ItemType::Card];

    pub fn name(self) -> &'static str {
        match self {
            ItemType::Mcq => "mcq",
            ItemType::Numeric => "numeric",
            ItemType::Written => "written",
            ItemType::Code => "code",
            ItemType::Card => "card",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemStatus {
    Draft,
    Reviewed,
    Flagged,
    Retired,
}

impl ItemStatus {
    pub fn name(self) -> &'static str {
        match self {
            ItemStatus::Draft => "draft",
            ItemStatus::Reviewed => "reviewed",
            ItemStatus::Flagged => "flagged",
            ItemStatus::Retired => "retired",
        }
    }
}

/// Where an item comes from: `{ spec = "R19-11:SWS_OS", section = "7.3" }`,
/// `{ code = "NeoOs/<path>" }` or `{ ref = "ISO C11 (N1570)", section = "6.7.3" }`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSource {
    pub spec: Option<String>,
    pub section: Option<String>,
    pub code: Option<String>,
    #[serde(rename = "ref")]
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeFile {
    pub note: String,
    #[serde(default, rename = "item")]
    pub items: Vec<Item>,
}

/// One practice item. The fields of every type are optional here; which
/// ones a type needs is checked in `check.rs`, so the message can say why.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ItemType,
    pub status: ItemStatus,
    pub prompt: String,
    /// The note part it practises, 1 to 4.
    pub part: Option<i64>,
    pub source: Option<ItemSource>,
    pub explanation: Option<String>,
    pub hint: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    // mcq
    pub options: Option<Vec<String>>,
    // mcq (index) and numeric (value)
    pub answer: Option<toml::Value>,
    // numeric
    pub answer_unit: Option<String>,
    pub tolerance: Option<f64>,
    pub abs_tolerance: Option<f64>,
    // written
    pub model_answer: Option<String>,
    pub rubric: Option<Vec<String>>,
    // code
    pub language: Option<String>,
    pub answer_file: Option<String>,
    pub starter: Option<String>,
    pub test: Option<String>,
    // card
    pub back: Option<String>,
}

// ---------------------------------------------------------------- privacy.toml and local.toml

/// Words that must never appear in the repository, and masks: a word of the
/// reference package (a customer suffix in a package name) and what stands
/// for it here, e.g. `[mask]` `Xyz = "Cust"`. `[rename]` maps a real name of
/// the reference package to its Neo name (`RealOs = "NeoOs"`, a prefix
/// `abc_ = "neo_"`, a file extension `xyz = "NEOXYZ"`). Masked and renamed
/// words are forbidden too.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivacyFile {
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub mask: BTreeMap<String, String>,
    #[serde(default)]
    pub rename: BTreeMap<String, String>,
}

impl PrivacyFile {
    /// Every forbidden word: the names, the masked and the renamed words.
    /// `_` at either end is dropped, so a prefix `abc_` is found in
    /// `abc_Name` (kb reads `_` as a space between words).
    pub fn forbidden(&self) -> Vec<&str> {
        let mut words: Vec<&str> = self
            .names
            .iter()
            .chain(self.mask.keys())
            .chain(self.rename.keys())
            .map(|word| word.trim_matches('_'))
            .filter(|word| !word.trim().is_empty())
            .collect();
        words.sort_unstable();
        words.dedup();
        words
    }

    /// What stands here for a word of the reference package → that word:
    /// first the renames, the longest Neo name first, then the masks.
    fn stand_ins(&self) -> Vec<(&str, &str)> {
        let mut renames: Vec<(&str, &str)> =
            self.rename.iter().map(|(real, neo)| (neo.as_str(), real.as_str())).filter(|(neo, _)| !neo.is_empty()).collect();
        renames.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(b.0)));
        let masks = self.mask.iter().map(|(word, masked)| (masked.as_str(), word.as_str())).filter(|(masked, _)| !masked.is_empty());
        renames.into_iter().chain(masks).collect()
    }

    /// The names a path written here may have in the reference package: the
    /// path itself, then with each Neo name or mask put back (alone and
    /// together). Only used to look up files on this machine.
    pub fn real_candidates(&self, path: &str) -> Vec<String> {
        let mut candidates = vec![path.to_string()];
        for (stand_in, real) in self.stand_ins() {
            let more: Vec<String> = candidates
                .iter()
                .filter(|candidate| candidate.contains(stand_in))
                .map(|candidate| candidate.replace(stand_in, real))
                .filter(|candidate| !candidates.contains(candidate))
                .collect();
            candidates.extend(more);
        }
        candidates
    }

    /// A name of the reference package as it may be shown here: renamed
    /// words (the longest first), then masked words, replaced.
    pub fn shown(&self, name: &str) -> String {
        let mut renames: Vec<(&String, &String)> = self.rename.iter().filter(|(real, _)| !real.is_empty()).collect();
        renames.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(b.0)));
        let mut shown = name.to_string();
        for (real, neo) in renames {
            shown = shown.replace(real.as_str(), neo);
        }
        for (word, masked) in &self.mask {
            if !word.is_empty() {
                shown = shown.replace(word.as_str(), masked);
            }
        }
        shown
    }

    /// The file kind of an extension renamed in `[rename]` (case ignored):
    /// its Neo name in lower case.
    pub fn renamed_kind(&self, extension: &str) -> Option<String> {
        self.rename.iter().find(|(real, _)| real.eq_ignore_ascii_case(extension)).map(|(_, neo)| neo.to_lowercase())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalFile {
    #[serde(default)]
    pub paths: LocalPaths,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalPaths {
    /// The root of the reference package (its package folders).
    pub reference_package: Option<String>,
    /// The AUTOSAR library: folders R4.0 … R25-11 with the PDFs.
    pub autosar_specs: Option<String>,
}
