//! `kb`: check, start and summarise the knowledge files of this repo.
//! See docs/FORMAT.md for the formats.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use kb_core::scaffold::{self, NewNote};
use kb_core::{Repo, find_root, index, kb_sched, practice, scan, site, stats};

#[derive(Parser)]
#[command(name = "kb", version, about = "Check, start and summarise the knowledge files of this repo (see docs/FORMAT.md)")]
struct Cli {
    /// Repo root. By default, the nearest folder above the current one that holds roadmap.toml.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check every file against docs/FORMAT.md. Exits with 1 when there are errors.
    Check {
        /// Also fail when there are warnings.
        #[arg(long)]
        strict: bool,
    },
    /// Start a Cornell note and its practice file in a topic, both as drafts.
    New {
        /// Topic id of roadmap.toml, e.g. compilers-gcc.
        topic: String,
        /// The file name: two digits and lower-case words, e.g. 01_compile_pipeline (07_NeoOs for a package page).
        stem: String,
        /// Note title [default: from the file name].
        #[arg(long)]
        title: Option<String>,
        /// concept, package, flow, tool or recipe [default: package for a package page, else concept].
        #[arg(long)]
        kind: Option<String>,
        /// An AUTOSAR source: RELEASE:DOCUMENT or RELEASE:DOCUMENT:SECTION, e.g. R19-11:SWS_OS:7.3. Repeat for more.
        #[arg(long, value_name = "SPEC")]
        spec: Vec<String>,
        /// A reference-package source: PACKAGE/PATH, e.g. NeoOs/neo_OsShell. Repeat for more.
        /// Without --spec and --code, the topic's spec and packages in roadmap.toml are cited.
        #[arg(long, value_name = "PATH")]
        code: Vec<String>,
    },
    /// Notes and items per topic, by status and type.
    Stats,
    /// Today's practice: due reviews first, then new items, in about 35
    /// minutes; reviewed items and glossary cards only.
    Today {
        /// The day to plan, YYYY-MM-DD [default: today at UTC+7].
        #[arg(long)]
        date: Option<String>,
        /// Review history: a progress file exported from the study site.
        #[arg(long, value_name = "FILE")]
        events: Option<PathBuf>,
        /// Print the plan as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Build the study site into site/book: the roadmap, the atlas, the
    /// glossary, a page per topic and its reviewed notes, through mdBook, plus
    /// the files that make it an app. It is a CI artifact, never deployed.
    Build {
        /// The site folder with book.toml [default: site/ in the repo].
        #[arg(long, value_name = "FOLDER")]
        site: Option<PathBuf>,
        /// Only write the mdBook sources into site/src; do not run mdBook.
        #[arg(long)]
        sources_only: bool,
        /// A preview with the drafts: draft notes and items too, each marked
        /// as a draft. Give it its own --site folder.
        #[arg(long)]
        drafts: bool,
    },
    /// Rewrite the topic index of README.md (between its markers) from roadmap.toml.
    Index {
        /// Write nothing; exit with 1 when the index is out of date.
        #[arg(long)]
        check: bool,
    },
    /// Count the files and module folders of each package in the reference
    /// package (local.toml) and write them into architecture.toml.
    Scan {
        /// Print what would change, and write nothing.
        #[arg(long)]
        dry_run: bool,
    },
}

/// Environment variable with extra forbidden words, one per line.
const PRIVACY_NAMES_VAR: &str = "KB_PRIVACY_NAMES";

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("kb: {message}");
            ExitCode::from(2)
        }
    }
}

fn root(given: Option<PathBuf>) -> Result<PathBuf, String> {
    match given {
        Some(root) if root.join(kb_core::repo::ROADMAP_FILE).is_file() => Ok(root),
        Some(root) => Err(format!("{} has no roadmap.toml", root.display())),
        None => {
            let here = std::env::current_dir().map_err(|error| format!("cannot read the current folder: {error}"))?;
            find_root(&here).ok_or_else(|| "no roadmap.toml here or in any folder above; pass --root".to_string())
        }
    }
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    let root = root(cli.root)?;
    let mut repo = Repo::load(&root);
    // Words can also come from the environment, so CI can check them
    // without privacy.toml being committed: one word per line.
    if let Ok(names) = std::env::var(PRIVACY_NAMES_VAR) {
        repo.privacy.names.extend(names.lines().map(str::trim).filter(|name| !name.is_empty()).map(String::from));
    }
    match cli.command {
        Command::Check { strict } => {
            if repo.privacy.forbidden().is_empty() {
                eprintln!("kb: note: no forbidden words to scan for; list them in privacy.toml or {PRIVACY_NAMES_VAR}");
            }
            let report = kb_core::check(&repo);
            let (errors, warnings) = (report.errors(), report.warnings());
            for diagnostic in report.sorted() {
                eprintln!("{diagnostic}");
            }
            let (notes, items) = repo.counts();
            println!("kb check: {} topics, {notes} notes, {items} items: {errors} errors, {warnings} warnings", repo.topics.len());
            Ok(if errors > 0 || (strict && warnings > 0) { ExitCode::FAILURE } else { ExitCode::SUCCESS })
        }
        Command::New { topic, stem, title, kind, spec, code } => {
            let created = scaffold::new_note(
                &repo,
                &NewNote { topic: &topic, stem: &stem, title: title.as_deref(), kind: kind.as_deref(), spec: &spec, code: &code },
            )?;
            for path in created {
                println!("created {}", relative(&root, &path));
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Stats => {
            let terms = repo.glossary.as_ref().map_or(0, |glossary| glossary.terms.len());
            print!("{}", stats::to_markdown(&stats::stats(&repo), terms));
            Ok(ExitCode::SUCCESS)
        }
        Command::Today { date, events, json } => {
            let today = date.unwrap_or_else(practice::today);
            let events = match events {
                Some(path) => {
                    let text = std::fs::read_to_string(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
                    practice::read_events(&text).map_err(|error| format!("{}: {error}", path.display()))?
                }
                None => Vec::new(),
            };
            let items = practice::items(&repo);
            let input = kb_sched::Input { units: practice::units(&items), items, today, events, config: kb_sched::Config::default() };
            let plan = kb_sched::plan(&input)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&plan).map_err(|error| error.to_string())?);
                return Ok(ExitCode::SUCCESS);
            }
            println!(
                "kb today, {}: {} reviews due ({} left for later), {} new of {} unseen, about {} minutes",
                plan.today, plan.due, plan.backlog, plan.new, plan.unseen, plan.minutes
            );
            if plan.done > 0 {
                println!("already practised today: {} items, about {} minutes", plan.done, plan.done_minutes);
            }
            for (index, item) in plan.items.iter().enumerate() {
                let recall = item.retrievability.map(|r| format!(", recall {:.0}%", r * 100.0)).unwrap_or_default();
                println!(
                    "{:>3}. {:<6} {} ({}, {}{recall})",
                    index + 1,
                    item.reason,
                    item.id,
                    item.unit,
                    format!("{:?}", item.kind).to_lowercase()
                );
            }
            if input.items.is_empty() {
                println!("No reviewed items yet: practice starts once practice items are marked reviewed.");
            }
            let forecast: Vec<String> = plan.forecast.iter().map(usize::to_string).collect();
            println!("Due in the next 7 days: {}", forecast.join(" "));
            for note in &plan.notes {
                eprintln!("kb: note: {note}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Build { site: folder, sources_only, drafts } => {
            let report = kb_core::check(&repo);
            if report.errors() > 0 {
                return Err(format!("kb check finds {} errors; fix them before building the site", report.errors()));
            }
            let mut draft_notes = 0;
            if drafts {
                if folder.is_none() {
                    return Err("kb build --drafts needs its own --site folder, apart from the site without drafts".into());
                }
                let (notes, items) = site::show_drafts(&mut repo);
                draft_notes = notes;
                println!("kb build: a preview with {notes} draft notes and {items} draft items, each marked as a draft");
            }
            let folder = folder.unwrap_or_else(|| root.join(site::SITE_DIR));
            let notes = site::write_sources(&repo, &folder)?;
            // In a preview the drafts are counted with the notes: say how many.
            let written = if drafts { format!("{notes} notes ({draft_notes} drafts)") } else { format!("{notes} reviewed notes") };
            println!("kb build: {} topics and {written} written for {}", repo.topics.len(), folder.display());
            if !sources_only {
                site::run_mdbook(&folder)?;
                let files = site::finish(&repo, &folder)?;
                println!("kb build: {files} files built, checked for forbidden words, secrets and file types");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Index { check } => {
            let roadmap = repo.roadmap.as_ref().ok_or("roadmap.toml could not be read; run kb check")?;
            let path = root.join(kb_core::repo::README_FILE);
            let readme = std::fs::read_to_string(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let updated = index::update(&readme, roadmap)?;
            let same = updated == readme.replace("\r\n", "\n");
            if check {
                println!("kb index: the README index is {}", if same { "up to date" } else { "out of date; run kb index" });
                return Ok(if same { ExitCode::SUCCESS } else { ExitCode::FAILURE });
            }
            if !same {
                write(&path, &updated)?;
            }
            println!("kb index: {}", if same { "the README index was up to date" } else { "README.md index rewritten" });
            Ok(ExitCode::SUCCESS)
        }
        Command::Scan { dry_run } => {
            let result = scan::scan(&repo)?;
            println!("kb scan: {} packages found, {} changed", result.found.len(), result.changed.len());
            for name in &result.changed {
                let counts = &result.found[name];
                let files: Vec<String> = counts.files.iter().map(|(kind, n)| format!("{kind} {n}")).collect();
                println!("  {name}: {} modules; {}", counts.modules, files.join(", "));
            }
            if !result.missing.is_empty() {
                println!("not found in the reference package: {}", result.missing.join(", "));
            }
            if !result.unlisted.is_empty() {
                println!("folders of the reference package that are no package here: {}", result.unlisted.join(", "));
            }
            if !dry_run && !result.changed.is_empty() {
                write(&root.join(kb_core::repo::ARCHITECTURE_FILE), &result.updated)?;
                println!("kb scan: architecture.toml updated; run kb check");
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}
