# kb

A command-line tool for the knowledge files of this repo. It checks them against
[docs/FORMAT.md](../../docs/FORMAT.md), starts new notes, keeps the README index in
step with `roadmap.toml`, counts the reference package's files, and plans each day's
practice. CI runs `kb check` on every push and pull request
([check.yml](../../.github/workflows/check.yml)).

| Command | What it does |
| --- | --- |
| `kb check [--strict]` | Checks every file. Prints each problem as `error:` or `warning:` with its file, and exits with 1 when there is an error (with `--strict`, also when there is a warning). |
| `kb new <topic id> <NN_stem> [--title …] [--kind …] [--spec …]… [--code …]…` | Creates `01_learning/<NN_stem>.md` and `04_practice/<NN_stem>.toml` in the topic's folder, both drafts that pass `kb check`. `--spec R19-11:SWS_OS:7.3` and `--code NeoOs/neo_OsShell` add sources; without them the topic's `spec` and `packages` are cited. A stem `NN_<package>` that is a package's page becomes a package page with its `#####` headings. |
| `kb index [--check]` | Rewrites the topic index of the root README between `<!-- index:start … -->` and `<!-- index:end -->` from `roadmap.toml`. `--check` writes nothing and exits with 1 when it is out of date. |
| `kb stats` | Planned notes, notes and items per topic, by status and by type, and the glossary's cards. |
| `kb today [--date <day>] [--events <file>] [--json]` | Today's practice from the reviewed items and the glossary cards: due reviews first, then new items, in about 35 minutes. `--events` reads the review history exported from the study site. See "The scheduler" below. |
| `kb build [--site <folder>] [--sources-only] [--drafts]` | Builds the study site into `site/book` (see "The study site" below). Refuses to build when `kb check` finds an error or when there is no forbidden word to scan for. |
| `kb scan [--dry-run]` | With `local.toml`: counts the files of each package of the reference package by kind and its module folders, and writes them into `architecture.toml` (only the `files` and `modules` lines). Neo and masked names are looked up with the real words of `privacy.toml` `[rename]` and `[mask]`, and an extension renamed there is counted under its Neo name; every name it prints is renamed and masked. Never runs in CI. |

`kb` finds the repo by looking for `roadmap.toml` in the current folder and the
folders above it; `--root <folder>` names it instead. Nothing is overwritten: `new`
stops if a file is already there.

The privacy scan reads the forbidden words from `privacy.toml` (not committed:
`names` and the real words of `[mask]` and `[rename]`, `_` at either end dropped)
and from the environment variable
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

## The study site

`kb build` turns the repo into a static site with [mdBook](https://rust-lang.github.io/mdBook/)
and mdbook-katex. CI ([site.yml](../../.github/workflows/site.yml)) uploads it as the
workflow artifact `site` (and `site-drafts` with the drafts), to download and open
locally. From `main` it also publishes both to Cloudflare Pages, as **public** sites
that anyone with the address can read: `https://kb-study-notes.pages.dev` and the
draft preview `https://drafts.kb-study-notes.pages.dev`. The draft preview is a
preview deployment, so it is public only while the Pages project's "Preview access"
(Settings > General) is off; with it on, it asks for a Cloudflare sign-in. CI builds
the main site with `KB_DRAFTS_URL` set to the preview, so a draft note is linked there
from its topic page and the home page.

The same main site, without the drafts, is also published to GitHub Pages at
`https://vuthach3001.github.io/Software_Architecture_Knowledge/` (job `pages`; the repo
is public). It needs Settings > Pages > Source: GitHub Actions. Every page links
relative to itself, so the site works under that path; only mdBook's `404.html` gets
its `<base>` set to the path in that job.

1. The Pages project `kb-study-notes` exists (`npx wrangler pages project create
   kb-study-notes --production-branch main`; a first run on `main` creates it too).
   Another name goes in the repo variable `CLOUDFLARE_PAGES_PROJECT`; it is in the
   address, so never a project, customer or company name.
2. Add the repo secrets `CLOUDFLARE_API_TOKEN` (a custom account token with Account >
   Cloudflare Pages > Edit) and `CLOUDFLARE_ACCOUNT_ID`. Without them nothing is
   published.

Only what `kb build` lets through goes out: its audit stops the build on a forbidden
word or a secret.

- **Pages.** A home page (links, counts, the topics with notes); the roadmap (every
  topic by zone and group, coloured by priority, with its count of notes); the package
  atlas (`architecture.toml`, a table per cluster); the glossary; a page per topic
  (its notes as a path, the planned notes not written yet, the topics inside it, then
  its README); and each reviewed note. Folders are titles in the menu, not pages.
- **Notes.** A note page drops `# Cornell Notes` and `## Topic:`, takes the note's
  title as its H1, and moves every other heading one level up, so `### Cue Column`,
  the `####` parts and `### Summary Section` become H2, H3 and H2. The site's script
  (`site/static/study.js`) opens a note step by step: the cue column, each part, the
  summary. The sources follow at the end; with `local.toml` they link to the AUTOSAR
  PDF and to the reference package folder on this machine (VS Code), and such a build
  is for this machine only.
- **Links.** Links to web pages, anchors and other published notes of the topic stay;
  every other link (resources, other folders, files) becomes its text, so nothing of
  the repo is copied in. A code span that names a note, such as `` `01_learning/03_adc.md` ``
  in a topic's table of notes, becomes a link to the note's page. With `KB_DRAFTS_URL`
  (an `https://` address), a link or code span naming a draft note goes to its page
  there, and the draft is listed with the planned notes as a link. mdBook's
  `{{#include}}` and the like are escaped.
- **Diagrams and images.** A ```` ```mermaid ```` block is drawn in the browser by
  `site/static/mermaid-init.js` with Mermaid, which `kb build` copies from
  `site/node_modules/mermaid/dist/mermaid.min.js` (`npm ci` in `site/`, pinned by
  `site/package.json` and its lock file; never a CDN). Without it the block stays code.
  In a dark theme every box is drawn alike: a dark panel, light text and a thin border,
  the accent colour unless the note fills the box itself (`classDef` or `style` with a
  hex `fill:`), whose hue, saturated, then becomes the border. In a light theme such a
  box keeps its fill and gets text that contrasts with it.
  The images a published note shows (`01_learning/assets/`) are copied beside its page,
  and SVGs are audited like pages. GitHub alerts (`> [!NOTE]`, `> [!TIP]`,
  `> [!WARNING]` …) become `div.kb-callout` boxes; `<details>` blocks pass as they are.
- **Today page.** `practice/questions.json` holds the reviewed items and a card per
  glossary term; the page plans with the scheduler built for WebAssembly
  (`sched.js` and `kb_sched.wasm`, which CI copies into `site/static/practice/`).
  Progress stays on the device; it can be exported for `kb today --events`.
- **Audit.** The pages kb writes, and then every page, script and data file of the
  output, are scanned for the forbidden words and secret patterns (local links taken
  out first); the output may hold only web files. A problem stops the build.
- **`--drafts`.** Draft notes and draft or flagged items are built too, each marked
  "(draft)", with a notice on top of each draft note. It needs its own `--site`
  folder (a copy of `site/` without `src/` and `book/`).

To build it here: install mdBook 0.5.4 and mdbook-katex 0.10.0, run `npm ci` in
`site/` (the first time, `npm install` writes `site/package-lock.json`: commit it), put KaTeX's
`katex.min.css`, `katex.min.js` and `fonts/*.woff2` in `site/static/katex/`, build the
scheduler for WebAssembly into `site/static/practice/` (the steps are in site.yml),
then run `kb build` and open `site/book/index.html`, or serve `site/book` with any
static server so the Today page can load its files. The site's own tests are in
[site/test](../../site/test/README.md).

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
| `kb-core/src/site.rs` | `kb build`: the pages, the practice items of the site, the audits |
| `kb-core/src/practice.rs` | Reviewed items, glossary cards and units for the scheduler |
| `kb-sched/src/` | The scheduler: `fsrs.rs` (FSRS-5), `lib.rs` (the plan), `date.rs`, `wasm.rs` (the WebAssembly interface) |
| `kb-core/src/tests.rs` | Tests on a small repo written into a temporary folder, plus a test that every example in FORMAT.md parses |
| `kb/src/main.rs` | The command line |
