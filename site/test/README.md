# Site tests

Tests of the study site's browser side (`site/static`, `site/kb.css`) and of the pages
`kb build` writes, on a tiny repository in `fixture/`. They need Node 22 or later and
nothing installed: no npm packages. Only the diagram check (`mermaid.mjs`, below) needs
Mermaid from `site/node_modules`.

## The fixture

`fixture/` is a repository in the knowledge base's layout (`docs/FORMAT.md`):

- topic `make-cmake` (`02_Software/05_Build-System/02_Make-CMake`, required, linked):
  - `01_dependency_driven_builds`, reviewed: cue questions, parts 1 to 4, a `#####`
    heading inside part 2 (`####` on the site), math, a web link, and a link to
    `../03_resources/vendor-slides.pdf` that kb turns into plain text;
  - its items `make-cmake-q-0001` (mcq), `-0002` (card), `-0003` (numeric, 10 s) and
    `-0004` (written), all reviewed;
  - `02_generated_file_lists`, a draft note with the draft item `make-cmake-q-0005`: only
    in a `--drafts` build, with "(draft)" in
    its title and the notice "Draft, not reviewed." on top;
  - in note 01 also a Mermaid flowchart, a `> [!TIP]` alert, an animated SVG of
    `01_learning/assets/` with its caption, and a `<details>` block;
  - `03_toolchain_files`, planned: no file, listed after the topic's path;
- topic `cmake`, nested in `make-cmake`, optional, no notes;
- topic `atlas-system-services`, recommended, with the package page `07_NeoOs` (nine
  `####` headings in part 2) and the card `atlas-system-services-q-0001`;
- glossary terms `OS` and `BSW`: the cards `glossary-os` and `glossary-bsw`.

## Building it

The site folder is a copy of `site/` without `src/` and `book/`. kb writes `src/` and
mdBook builds `book/`; then the scheduler (`tools/kb/kb-sched/sched.js` and
`kb_sched.wasm`, built for `wasm32-unknown-unknown`) and KaTeX go into the book, as in CI.

```sh
SITE="$RUNNER_TEMP/site"              # any empty folder
kb --root site/test/fixture build --site "$SITE"
BOOK="$SITE/book"
cp tools/kb/kb-sched/sched.js tools/kb/target/wasm32-unknown-unknown/release/kb_sched.wasm "$BOOK/practice/"
```

Mermaid comes from `site/node_modules` (`npm ci` in `site/` first); with
`KB_NEEDS_MERMAID=1`, `pages.mjs` also checks that `kb build` copied it.

A second build with `--drafts` (into another folder, `$DRAFTS`) is checked by `pages.mjs`.

## The tests

Each takes the book folder as its first argument and exits 1 on a failure.

| Command | Checks |
| --- | --- |
| `node site/test/study.mjs "$BOOK"` | study.js: a topic's path, a note's steps (Cue Column, the parts, Summary Section), quick questions (cards included), the roadmap's "started" marks. Also runs on `site/static` without a build. |
| `node site/test/practice.mjs "$BOOK"` | practice.js and the built `practice/questions.json`: the published items, topics as units, the glossary cards, the scheduler's plan (cards half a minute), numeric checking, Markdown, sync records, key phrases. Needs `practice/sched.js` and `practice/kb_sched.wasm` in the book. |
| `node site/test/pages.mjs "$BOOK"` | The pages kb builds, against what the scripts and styles expect: note pages cut into the right steps with `p.kb-sources` last in `<main>`, the topic page's `kb-course`, `kb-path` and `kb-planned`, the roadmap's zones and chips, the atlas, the glossary, the home page's links and counts, and no Vietnamese left in the site's scripts. |
| `node site/test/pages.mjs "$DRAFTS" --drafts` | The same on the `--drafts` build: the draft note is built, on the path, marked "(draft)" and with its notice on top. |
| `node site/test/links.mjs "$BOOK"` | Every relative link of every page leads to a file of the site. |
| `node site/test/search.mjs "$BOOK"` | mdBook's own search index, run under Node: "prerequisite" finds the reviewed note. Other queries can be given as `"<query> => <page prefix>"` (or `=> -` for none). |

### The diagrams

On the site a diagram Mermaid cannot read silently stays a code block. `mermaid.mjs`
reads every ```` ```mermaid ```` block of every `.md` under the area folders (the
top-level `NN_…` folders) with the Mermaid of `site/package.json`, and exits 1 on one it
cannot read, named by file, line and number (also as a GitHub annotation). It takes a
repository root, not a book, and needs `npm ci` in `site/` first:

```sh
(cd site && npm ci --ignore-scripts)
node site/test/mermaid.mjs .                                                  # the notes
node site/test/mermaid.mjs site/test/fixture --bad site/test/mermaid-bad.md   # its own test
```

"Read" is what Mermaid does before it draws: `mermaid.parse()`, then the diagram's data
compiled by its getters, which the renderer calls first. Some mistakes only show there:
a Gantt task name with a colon and then a comma parses, but its tasks do not compile.
Drawing the SVG needs a browser and is not checked. Each diagram is also read as
restyled by `mermaid-init.js` for a dark and a light theme. Mermaid runs in Node without
a DOM; only its DOMPurify needs one, and gets stand-ins that keep the text unchanged.

`--bad <file>` is the check's own test: every diagram in that file must be refused.
`mermaid-bad.md` holds known-bad diagrams (the Gantt colon, a semicolon in a sequence
message, a broken edge in a list item, an unknown type in a block quote) and one good
diagram inside another fence, which must not be taken for a diagram.

### In a browser

`browser.mjs` opens a page in headless Chrome or Edge through the DevTools protocol,
waits for a selector, then checks the text of an element:
`node site/test/browser.mjs <chrome> <url> <wait for> <element> <expected text> [<click first>]`.
The book must be served over http (the pages fetch `questions.json`), for example with
`python3 -m http.server 8000 --directory "$BOOK"`:

```sh
URL=http://127.0.0.1:8000
TOPIC=$URL/02_Software/05_Build-System/02_Make-CMake
node site/test/browser.mjs "$CHROME" $URL/practice/index.html "#start" "#summary" "new"
node site/test/browser.mjs "$CHROME" $URL/practice/index.html "#card article.item" ".meta" "NEW" "#start"
node site/test/browser.mjs "$CHROME" $TOPIC/index.html ".kb-next" ".kb-stats" "notes studied"
node site/test/browser.mjs "$CHROME" $TOPIC/01_dependency_driven_builds.html ".kb-stepbar" ".kb-count" "STEP 1/6"
node site/test/browser.mjs "$CHROME" $URL/roadmap.html ".kb-roadmap" '.kb-chip[data-topic="make-cmake"]' "Make / CMake"
```
