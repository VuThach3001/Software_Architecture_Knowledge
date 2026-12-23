# Rules for this repo

This private repo is my knowledge base for embedded systems engineering. It follows
the Embedded Engineering Roadmap folder for folder (the NeoLearning layout) and links
every topic to a production AUTOSAR-Classic engine-ECU software, called **the
reference package**. These rules apply to every change, by me or by an AI.

## What is where

- `docs/FORMAT.md` is the reference for every file format. Read it before writing a
  note, a practice file, `roadmap.toml`, `architecture.toml` or `glossary.toml`.
- Areas `01_Hardware` … `06_Product_Concepts` mirror NeoLearning. Folders are only
  added, never renamed or moved. A topic folder has `README.md`, `01_learning/`,
  `02_example/`, `03_resources/` and `04_practice/`.
- General knowledge lives in the roadmap topics; `02_Software/19_AUTOSAR` holds AUTOSAR
  Classic as a standard. Everything specific to the reference package lives in
  `05_Advanced-Topics/03_ECU-Software-Architecture` (units `01_` … `17_` and the package
  atlas `18_Package-Atlas`). The two sides link to each other.
- `roadmap.toml` lists every topic folder; `architecture.toml` every package of the
  reference package; `glossary.toml` the terms (also flashcards).
- `tools/kb` is the `kb` tool (Rust); `site/` is the study site (`kb build`).
  `kb check` must pass before anything is merged; CI runs it on every PR.
- `docs/BACKLOG.md` mirrors the GitHub project board.

## Confidentiality

- The reference package is named only "the reference package". Its project or
  variant identifier, customer and OEM names, names of people, internal host names,
  tokens and company documents never appear in the repo: not in files, commit
  messages, branch names, issues or pull requests.
- Customer-specific package names are masked: the customer suffix becomes `Cust`.
- Names specific to the reference package are written as neutral **Neo names** that
  keep the idea: packages get a `Neo` prefix (`NeoAirMod`, `NeoOs`), vendor module
  prefixes become `neo_` / `neof_` / `neom_`, OS objects follow `NeoTask_C<core>_<partition><instance>_<raster>`,
  `NeoIsr_…`, `NeoTable_…`, `NeoApp_<core>_<partition>_<instance>`, component classes
  `NeoBC`, `NeoMC`, `NeoFC` …, tool and format names get a Neo name of what they do
  (`NeoParVar`, `NEOBAM`), and the workspace folders are `_neogen`, `_neoout`,
  `_neolog`, `_neofwd`, `NeoConf`. Names that AUTOSAR or a public tool defines stay as
  they are (`Platform_Types.h`, `EcuM`, `Rte_*`, `RTA-OS`). The map from Neo names to
  the real ones is kept outside the repo and is never committed.
- Folder layouts, file counts, own-words descriptions and self-written snippets are
  fine. Public tool, vendor and standard names are fine.
- No verbatim source code, configuration or specification text. A code fence longer
  than 15 lines is a warning; examples are short and self-written.
- No company files: spreadsheets, PDFs and exports of the reference package stay
  outside the repo (`/*.xlsx` is ignored).
- `privacy.toml` (not committed) and the secret `KB_PRIVACY_NAMES` list the forbidden
  words; `kb check` and `kb build` scan for them and for secret patterns.
- `local.toml` (not committed) holds the paths of the reference package and the
  AUTOSAR specification library on my machine.

## Content

- Notes are in English, in my own words, in the Cornell layout of `docs/FORMAT.md`:
  Cue Column → Notes Section (1. Essence, 2. In the Reference Package, 3. Worked
  Example, 4. Elsewhere) → Summary Section. The Summary Section is mine, written from
  memory after practising: an AI leaves its placeholder.
- Every note cites its sources: AUTOSAR documents by release, document and section;
  the reference package by package and path; general knowledge by public document
  (language standard, POSIX, tool manual) and section. Nothing is written that the sources do
  not support. Uncertain facts are marked "(to verify)".
- AUTOSAR is cited from R19-11 unless a note says otherwise (R4.2.2 as fallback;
  newer releases when a module only exists there).
- Ids are stable and never reused (one exception: the Neo renaming changed the atlas
  note id `…-n-07-<os package>` to `atlas-system-services-n-07-neoos`). Nothing is deleted: an unwanted note gets
  `status: retired`, an item `status = "retired"`.
- Every note has a practice file with quiz items and flashcards.

## Licences

- The roadmap text and picture are by Meysam Parvizi, CC BY-SA 4.0, kept with
  attribution; links taken from them are attributed on each topic page.
- AUTOSAR specifications are not copied; they are cited by file name and section.

## AI

- An AI drafts notes and practice only through a pull request, with status `draft`.
  Only I set `reviewed`, after checking the draft against its sources.
- A reviewed note or item is changed by an AI only when I flag it or ask for it.
- Drafts never skip `kb check`; an AI never weakens a check to make it pass.
- Each change goes on its own branch and pull request and is merged only after my OK.
