# kb

A command-line tool for the knowledge files of this repo. It checks them against
[docs/FORMAT.md](../../docs/FORMAT.md), starts new notes, keeps the README index in
step with `roadmap.toml`, counts the reference package's files, and plans each day's
practice. CI runs `kb check` on every push and pull request
([check.yml](../../.github/workflows/check.yml)).

| Command | What it does |
| --- | --- |
| `kb check [--strict]` | Checks every file. Prints each problem as `error:` or `warning:` with its file, and exits with 1 when there is an error (with `--strict`, also when there is a warning). |
| `kb new <topic id> <NN_stem> [--title …] [--kind …] [--spec …]… [--code …]…` | Creates `01_learning/<NN_stem>.md` and `04_practice/<NN_stem>.toml` in the topic's folder, both drafts that pass `kb check`. `--spec R19-11:SWS_OS:7.3` and `--code EbOs/rba_OsShell` add sources; without them the topic's `spec` and `packages` are cited. A stem `NN_<package>` that is a package's page becomes a package page with its `#####` headings. |
| `kb index [--check]` | Rewrites the topic index of the root README between `<!-- index:start … -->` and `<!-- index:end -->` from `roadmap.toml`. `--check` writes nothing and exits with 1 when it is out of date. |
| `kb stats` | Planned notes, notes and items per topic, by status and by type, and the glossary's cards. |
| `kb today [--date <day>] [--events <file>] [--json]` | Today's practice from the reviewed items and the glossary cards: due reviews first, then new items, in about 35 minutes. `--events` reads the review history exported from the study site. See "The scheduler" below. |
| `kb scan [--dry-run]` | With `local.toml`: counts the files of each package of the reference package by kind and its module folders, and writes them into `architecture.toml` (only the `files` and `modules` lines). Masked names are looked up with the word of `privacy.toml` `[mask]`; every name it prints is masked. Never runs in CI. |

`kb` finds the repo by looking for `roadmap.toml` in the current folder and the
folders above it; `--root <folder>` names it instead. Nothing is overwritten: `new`
stops if a file is already there.

The privacy scan reads the forbidden words from `privacy.toml` (not committed:
`names` and the words of `[mask]`) and from the environment variable
`KB_PRIVACY_NAMES`, one word per line; CI sets it from the repo secret of the same
name. It covers every file git tracks or would add (`git ls-files --cached
--others --exclude-standard`), and also looks for secret patterns. A message shows
only a word's first letter and length, so a CI log never repeats it.

With `local.toml`, `kb check` also looks up each cited AUTOSAR document in the
specification library (`<autosar_specs>/<release>/…/AUTOSAR_<document>.pdf` or
`AUTOSAR_CP_<document>.pdf`) and each cited path in the reference package, and warns
when one is missing.

## The scheduler

`kb-sched` (a crate of its own, with only serde) plans each day's practice. The site
runs the same code, built for WebAssembly, so the phone and the desktop agree.

- **Units:** each topic is a unit (its id), and the glossary is the unit `glossary`
  with one flashcard per term (`glossary-<abbr>`). Weights and exam dates are set per
  device on the site; `kb today` gives every unit weight 1.
- **Memory model:** FSRS-5, the forward step with its published default parameters.
  Progress is an append-only list of review events (item, local time, rating 1 Again
  to 4 Easy); a card's stability and difficulty come from replaying its events, so two
  devices with the same events agree.
- **The day:** due reviews first, least remembered first; then new items, at most 20,
  shared between units by weight; at most one written answer; all within 35 minutes.
  An item takes 1 minute (MCQ), 3 (numeric), 15 (written or code) or half a minute
  (flashcard). Reviews that do not fit are the backlog: counted, not shown. What was
  practised earlier the same day counts against the day's minutes, new items and
  written answer.
- **Exams:** a unit with an exam within 21 days weighs up to three times more, and no
  interval runs past the day before its exam.
- **Interleaving:** no two items of the same note in a row where another note can go
  between.

`kb-sched/sched.js` loads the WebAssembly build in a browser or Node; CI builds it
(`cargo build -p kb-sched --release --target wasm32-unknown-unknown`) and checks it
gives the same plan as the native build (`kb-sched/test/wasm.mjs` against
`test/expected.json`).

## Build and run

This tool is built and tested on a machine with Rust and in CI; it needs Rust 1.88 or
newer.

```sh
cargo run --manifest-path tools/kb/Cargo.toml -- check
cargo test --manifest-path tools/kb/Cargo.toml
```

On Windows without the Visual Studio C++ build tools, use the GNU toolchain
(`rustup toolchain install stable-x86_64-pc-windows-gnu`) and add
`+stable-x86_64-pc-windows-gnu` after `cargo`.

## Layout

| Path | What is there |
| --- | --- |
| `kb-core/src/model.rs` | The file formats as Rust types; unknown keys are refused |
| `kb-core/src/repo.rs` | Reading the repo: roadmap, atlas, glossary, each topic's notes and practice files; the list of committed files |
| `kb-core/src/check.rs` | The checks of `kb check` |
| `kb-core/src/text.rs` | NFC, matching whole words, Markdown headings and fences, math stripping, word counts, ids, secret patterns |
| `kb-core/src/index.rs` | `kb index`: the README topic index |
| `kb-core/src/scan.rs` | `kb scan`: file counts of the reference package |
| `kb-core/src/stats.rs`, `scaffold.rs` | `kb stats`, `kb new` |
| `kb-core/src/practice.rs` | Reviewed items, glossary cards and units for the scheduler |
| `kb-sched/src/` | The scheduler: `fsrs.rs` (FSRS-5), `lib.rs` (the plan), `date.rs`, `wasm.rs` (the WebAssembly interface) |
| `kb-core/src/tests.rs` | Tests on a small repo written into a temporary folder, plus a test that every example in FORMAT.md parses |
| `kb/src/main.rs` | The command line |
