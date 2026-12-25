# File formats

This repository holds knowledge as plain files: notes in Markdown, everything else
in TOML. The `kb` tool (in `tools/kb`) reads them to check them, build the study
site and pick each day's practice. This page is the reference for all of them;
`kb check` enforces the rules marked **error** and reports those marked **warning**.

| File | Written by | Purpose | On the study site? |
| --- | --- | --- | --- |
| `roadmap.toml` | foundation generator, then by hand | Zones, groups and topic folders of the roadmap | yes |
| `architecture.toml` | by hand; counts by `kb scan` | Clusters and packages of the reference package (the atlas) | yes |
| `glossary.toml` | by hand | Abbreviations and terms; every term is also a flashcard | yes |
| `<topic>/README.md` | by hand | The topic page in NeoLearning format | yes |
| `<topic>/01_learning/NN_stem.md` | me, or a reviewed AI draft | Cornell notes | reviewed ones only |
| `<topic>/04_practice/NN_stem.toml` | me, or a reviewed AI draft | Quiz items and flashcards of one note | reviewed ones only |
| `<topic>/02_example/` | me | Self-written example code | linked |
| `<topic>/03_resources/` | me | Links and citations only: no PDFs, no company files | linked |
| `local.toml` | me, not committed | Where the reference package and the AUTOSAR specs are on my machine | never |
| `privacy.toml` | me, not committed | Words that must never appear in the repository | never |

## General rules

- **Text.** Files are UTF-8 in Unicode NFC (**error** otherwise). Notes are in English.
- **Math** is LaTeX between `$…$` (inline) or `$$…$$` (display).
- **Unknown keys** in any TOML file are an **error**, so a typo cannot hide a field.
- **Own words only.** No source code, configuration or specification text is copied.
  A code fence longer than 15 lines in a Markdown file of the areas is a **warning**:
  examples are short and self-written. Mermaid diagrams are not counted (see
  [Diagrams and images](#diagrams-and-images)); they are scanned like any other text.
- **Nothing is deleted.** A note or item that is no longer wanted gets
  `status: retired` and keeps its id, so ids are never reused.
- **Ids** are lower case: letters, digits and `-`, unique in the whole repository (**error**).

## Folders

The layout follows NeoLearning folder for folder; this repository only adds folders,
it never renames or moves one. Every folder has a `README.md`.

- A **group** folder lists its children. It is a `[[folder]]` in `roadmap.toml`.
- A **topic** folder is a `[[topic]]` in `roadmap.toml` (**error** when a topic folder
  has no entry or an entry has no folder). A topic may sit inside another topic
  (`02_Make-CMake/02_Cmake`); the index lists it indented under its parent. Any other
  folder in the areas is an **error**, and so is a folder without `README.md`. Its shape:

```
<Topic>/
  README.md                      Overview, Learning Resources, Key Concepts, Notes,
                                 In the Reference Package, Practice, Code Examples
  01_learning/NN_snake_case.md   Cornell notes
  01_learning/assets/            the notes' own images (NN_stem-name.svg, .png, .gif)
  02_example/                    self-written example code
  03_resources/                  links and citations
  04_practice/NN_snake_case.toml practice for the note of the same stem
```

A topic is **linked** (`link = true`: it has notes about the reference package) or
not (`link = false`): **reserved** while it has a README only, **general** once it has notes of
general knowledge. Part 2 of such a note stays short: where the reference package shows the
idea, or that this repository records no use of it there.

## `roadmap.toml`

```toml
[site]
title = "Embedded and AUTOSAR Architecture Knowledge"
spec_release = "R19-11"        # AUTOSAR release cited by default
spec_fallback = "R4.2.2"       # used when a document is not in spec_release

[[zone]]
id = "software"                # software | sw-hw | hardware | soft-skills | advanced
title = "Software"

[[folder]]
path = "02_Software/05_Build-System"
title = "Build System"

[[topic]]
id = "compilers-gcc"
path = "02_Software/05_Build-System/01_Compilers-GCC"
title = "Compilers / GCC"
group = "Build System"         # the box group on the roadmap page
zone = "software"
priority = "required"          # required | recommended | optional (roadmap picture)
link = true                    # linked to the reference package
added = false                  # true when the folder is not part of the original roadmap
planned = ["01_compile_pipeline_preprocess_to_object", "02_compiler_flags_that_matter"]
spec = ["R19-11:SWS_CompilerAbstraction", "R19-11:SWS_MemoryMapping"]
packages = ["NeoCel"]
```

| Table | Required | Optional |
| --- | --- | --- |
| `[site]` | `title`, `spec_release` | `spec_fallback` |
| `[[zone]]` | `id`, `title` | |
| `[[folder]]` | `path`, `title` | |
| `[[topic]]` | `id`, `path`, `title`, `group`, `zone`, `priority`, `link`, `added` | `planned`, `spec`, `packages` |

Checks: `path` exists (**error**); `zone` is a declared zone (**error**); every name in
`packages` is a package of `architecture.toml` (**error**); a `planned` stem is a note
file name (**error**) — one that has no note yet is listed as planned on the site, a note
that is not in `planned` is fine; `spec` is `<release>:<document>` (**error**; with
`local.toml`, a document missing from the library is a **warning**); `group` is the title
of the parent folder or parent topic (**warning**).
Topic id prefixes: `ar-` under `02_Software/19_AUTOSAR`, `ecu-`, `ecu-bsw-`, `ecu-asw-`
and `atlas-` under `05_Advanced-Topics/03_ECU-Software-Architecture`, none elsewhere (**error**).

The topic index of the root `README.md`, between `<!-- index:start (generated: kb index) -->`
and `<!-- index:end -->`, is written by `kb index` from this file; `kb check` gives a
**warning** when it is out of date.

## `architecture.toml`

```toml
[[cluster]]
id = 15
title = "System Services"
layer = "services"   # application | device-encapsulation | services | ecu-abstraction | mcal
                     # | complex-driver | rte | library | configuration | customer | simulation | workspace
atlas = "05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services"

[[package]]
name = "NeoOs"
cluster = 15
title = "Operating System"
purpose = "AUTOSAR OS with its shell, scheduling extension and target port."
page = "…/18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md"
autosar = ["Os"]
files = { arxml = 12, c = 40, h = 90 }   # written by kb scan
modules = 6                              # written by kb scan
masked = false                           # true: the name was masked (customer suffix → Cust)
```

A `purpose` ending in `(to verify)` was inferred and is checked when the package page is written.

Checks: cluster ids and package names are unique and a package's `cluster` exists
(**error**); `atlas` is a `[[topic]]` (**error**); `page` is
`<atlas>/01_learning/NN_<name>.md` (**error**); `masked = true` needs `Cust` in the name
(**error**). `kb scan` rewrites only the `files` and `modules` lines.

## `glossary.toml`

```toml
[[term]]
abbr = "BswM"
meaning = "BSW Mode Manager"
explain = "Arbitrates mode requests with rules and runs action lists."
topic = "ar-mode-management"     # a topic id (error otherwise)
```

Every term is also a flashcard (front: `abbr`, back: `meaning` and `explain`), with the id
`glossary-<abbr in kebab case>`, practised as the unit `glossary`. Checks: `abbr` is unique,
case ignored, and its card id is unique (**error**); `topic` is a topic id (**error**).

## Notes: `01_learning/NN_snake_case.md`

The file name is two digits, `_`, then lower-case words joined by `_`
(`01_compile_pipeline_preprocess_to_object.md`); a package page uses the package name
(`07_NeoOs.md`). `NN` is the order inside the topic. The layout is the NeoLearning Cornell
note, question first, with fixed parts:

```markdown
---
id: compilers-gcc-n-01-compile-pipeline-preprocess-to-object
title: The compile pipeline, from preprocessor to object file
kind: concept
packages: [NeoCel]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1" }
  code:
    - { package: NeoCel, path: "NeoCel/<module folder>", symbols: [FUNC, P2VAR] }
status: draft
---

# Cornell Notes

## Topic: The compile pipeline, from preprocessor to object file

### Cue Column
- What does the preprocessor hand to the compiler?
- …

### Notes Section

#### 1. Essence
General knowledge, cited to the standard or specification.

#### 2. In the Reference Package
Packages, folders, files, configuration, generated output, who calls whom.

#### 3. Worked Example
Optional: one trace through the flow.

#### 4. Elsewhere
What an alternative toolchain uses for the same job.

### Summary Section
(I write this part myself, from memory, after practising.)
```

- Front matter: `id`, `title`, `kind` (`concept`, `package`, `flow`, `tool`, `recipe`),
  `sources` (at least one `spec`, `code` or `ref` entry) and `status` (`draft`, `reviewed`,
  `retired`) are required; `packages` and `tags` are optional.
- `id` is `<topic id>-n-<file stem in kebab case>` (**error** otherwise).
- Headings: `# Cornell Notes` and `## Topic: <title>` first, nothing else before the
  Cue Column; then `### Cue Column`, `### Notes Section` with `#### 1. Essence`,
  `#### 2. In the Reference Package`, optional `#### 3. Worked Example`,
  `#### 4. Elsewhere`, then `### Summary Section`, in this order (**error** otherwise).
  Deeper headings (`#####` …) may appear inside a part; a `#` or `##` heading after the
  Cue Column is an **error**. A `## Topic:` that differs from `title` is a **warning**.
  On the site the title becomes the page heading and the parts move up one level, so
  the note is read step by step: cue column, each part, summary.
- The file name is `NN_snake_case`, or `NN_<package>` for a package page (**error** otherwise).
- General topics weight part 1 and keep part 2 short, pointing at the advanced note;
  topics under `05_Advanced-Topics/03_ECU-Software-Architecture` weight part 2 and keep
  part 1 as a recap that links back to the general topic.
- A package page (`kind: package`) has these `#####` headings inside part 2:
  Purpose · Position · Folder tree · Files by role · Configuration and generated output ·
  Interfaces in and out · Scheduling · AUTOSAR mapping · Related topics.
- **Sources.** `spec`: `release` (a folder of the AUTOSAR library), `document` (the file
  name without `AUTOSAR_` / `AUTOSAR_CP_` and `.pdf`), optional `section`. `code`: `package`
  (in `architecture.toml`, **error** otherwise), `path` inside the reference package,
  optional `symbols`. `ref`: a public document that is neither, such as a language standard,
  POSIX or a tool manual: `title` with its edition, optional `section` and `url`
  (`https://`, **error** otherwise), e.g.
  `- { title: "ISO C11 (draft N1570)", section: "6.7.3", url: "https://…" }`; an AUTOSAR
  document is never a `ref` (**error**). With `local.toml`, `kb check` also checks that the document and the
  path exist (**warning**), and a local build makes them clickable.
- More than about 1,500 words is a **warning**. Words are counted outside code, math and
  front matter.
- A `reviewed` note whose Summary Section is empty or still the placeholder is a **warning**.
- `kb new <topic id> <NN_stem> [--title …] [--kind …] [--spec R19-11:SWS_OS:7.3]… [--code NeoOs/<path>]…`
  writes a draft note and its practice file; without `--spec` and `--code` it cites the
  topic's `spec` and `packages`.

## Diagrams and images

A note shows its idea in a picture where one helps: a flow or an architecture note
opens part 1 or part 2 with a diagram before the prose. Every diagram and image is
drawn for this repository. A figure of an AUTOSAR specification or of the reference
package's documents is never copied, traced or screenshotted; draw your own after
reading it, and cite the source in the front matter.

- **Mermaid** first: a ```` ```mermaid ```` block renders on GitHub and on the site,
  in the site's light or dark theme (a click enlarges it). Pick the type by what it
  shows:

  | Shows | Mermaid type |
  | --- | --- |
  | Structure: layers, modules, dependencies | `flowchart` (`LR` or `TB`) |
  | Calls between modules over time | `sequenceDiagram` (timing in `Note` lines) |
  | Modes and transitions (ECU states, NM, the OS) | `stateDiagram-v2` |
  | Build steps and start-up order over time | `gantt` |

  One idea per diagram; a diagram that needs a legend is two diagrams. Mermaid blocks
  are not counted by the 15-line code rule, and are scanned for forbidden words.

```mermaid
sequenceDiagram
  participant App as SWC
  participant Rte as RTE
  participant Com as Com
  App->>Rte: Rte_Write_Speed(value)
  Rte->>Com: Com_SendSignal(id, &value)
  Note over Com: sent with the next period of its I-PDU
```

- **Images** are files of the topic's `01_learning/assets/`, named
  `<NN_stem>-<name>.svg` (or `.png`, `.gif`), and linked relatively:
  `![Alt text](assets/01_compile_pipeline-stages.svg)`. Prefer SVG written as text;
  an animated SVG is the "gif" of this repository (keep loops short, honour
  `prefers-reduced-motion`, and make the first frame meaningful as a still). An image
  that does not exist is an **error**; one outside `assets/` or on the web is an
  **error**; a name that does not start with the note's stem, or a kind other than SVG,
  PNG or GIF, is a **warning**; a file over 2 MB is a **warning**. SVG files are text and
  are scanned for forbidden words and secrets like every other file. `kb build` copies the
  images a published note shows beside its page.
- **Every image has alt text** (between the brackets) and a caption line under it, in
  italics, one or two sentences saying what to see.
- **Callouts** are GitHub alerts, used sparingly and a few lines long: `> [!NOTE]`,
  `> [!TIP]` and `> [!WARNING]` (`[!IMPORTANT]` and `[!CAUTION]` also work). The site
  shows them as coloured boxes in every theme. The alert's lines all start with `>`.
- **Folded detail** goes in `<details>`: derivations, long tables, deep dives the page
  can do without. Leave a blank line after `<summary>…</summary>` and before
  `</details>`, so the Markdown inside is read, on GitHub and on the site alike.

```md
> [!WARNING]
> `Rte_Write` only queues the value: Com sends it with its I-PDU's next period.

<details>
<summary>The timing in detail</summary>

Own words, a table or a derivation.

</details>
```

## Practice: `04_practice/NN_snake_case.toml`

Practice for one note; the file name equals the note's. Five item types; none needs AI to check.

```toml
note = "compilers-gcc-n-01-compile-pipeline-preprocess-to-object"

[[item]]
id = "compilers-gcc-q-0001"
type = "mcq"
status = "draft"
part = 1
prompt = "Which step turns `#include` and macros into plain C?"
options = ["Preprocessor", "Compiler proper", "Assembler", "Linker"]
answer = 0
explanation = "The preprocessor expands includes and macros before compilation."

[[item]]
id = "compilers-gcc-q-0002"
type = "card"
status = "draft"
prompt = "What does `-ffunction-sections` (or its equivalent) give the linker?"
back = "One section per function, so unused functions can be removed and each can be placed on its own."

[[item]]
id = "compilers-gcc-q-0003"
type = "numeric"
status = "draft"
prompt = "A map file shows `.text` from 0x0010_0000 to 0x0013_FFFF. How many KiB is that?"
answer = 256
answer_unit = "KiB"

[[item]]
id = "compilers-gcc-q-0004"
type = "written"
status = "draft"
prompt = "Why does an ECU build compile with one section per function and per data object?"
model_answer = """…"""
rubric = ["Dead-code removal", "Placement by the linker file", "Smaller, predictable image"]
```

The file's `note` is the id of the note with the same file name (**error** otherwise, and
a practice file without its note is an **error**); a note without a practice file is a
**warning**. Every item has `id` (`<topic id>-q-<anything>`), `type`, `status` (`draft`, `reviewed`,
`flagged`, `retired`) and `prompt`; it may have `part` (1 to 4: the note part it practises),
`explanation`, `hint`, `source` (`{ spec = "R19-11:SWS_OS", section = "7.3" }` or
`{ code = "NeoOs/<path>" }` or `{ ref = "ISO C11 (draft N1570)", section = "6.7.3" }`) and `tags`.

| Type | Required | Optional | How it is checked |
| --- | --- | --- | --- |
| `mcq` | `options` (2 to 6, all different), `answer` (index from 0) | | The chosen index equals `answer`. Options are shuffled. |
| `numeric` | `answer`, `answer_unit` | `tolerance` (relative, default 0.02), `abs_tolerance` (0: exactly) | Within the tolerance. `answer = 0` needs `abs_tolerance` (**error**). |
| `written` | `model_answer`, `rubric` (3 to 6 points) | | I compare with the model answer, tick the rubric points, rate how it went. |
| `code` | `language`, `answer_file`, `test` | `starter` | My answer is saved as `answer_file`, then `test` runs in the topic folder and must exit 0. |
| `card` | `back` | | Flashcard: I recall, flip, rate how it went. Half a minute in the day's plan. |

A field that the item's type does not use is an **error**, and so is a `source` that is
not exactly one of `spec` or `ref` (each with an optional `section`) or `code`.

MCQ lint: an option "all of the above" or "none of the above" is an **error**; a correct
option more than 1.5 times as long as the longest other option is a **warning**.

## Confidentiality

The reference package is a real product; this repository describes it in own words only.

- It is called **the reference package**. Its project or variant identifier, customer
  names, people, internal hosts and tokens never appear anywhere in the repository.
- Customer-specific package names are masked: the customer suffix becomes `Cust`.
- Package, module, file and symbol names, and public tool and standard names, are fine.
- `kb check` and `kb build` report as an **error** any word in `privacy.toml`
  (`names = ["…"]` and the real words of `[mask]` and `[rename]`, case ignored, as whole
  words; `_` at either end is dropped, so `abc_` is found in `abc_Name`), and secret
  patterns (JWTs, GitHub, AWS, Slack and Google keys, private keys). A message shows only
  the word's first letter and length. `privacy.toml` is not committed; CI reads the words
  from the repo secret `KB_PRIVACY_NAMES`, one per line. The scan covers every file git
  tracks or would add, `privacy.toml` and `local.toml` excepted.
- `[mask]` maps a word of the reference package to what stands for it here. `[rename]`
  maps a real name of the reference package (a package, a prefix, a file extension) to
  its Neo name; it is the private Neo map. `kb scan` and the `local.toml` path checks
  put the real words back to find the real folder, and `kb scan` counts a renamed
  extension under its Neo name; nothing else ever sees them.

```toml
# privacy.toml (not committed)
names = ["…"]          # project identifier, customers, people, hosts

[mask]
"…" = "Cust"           # customer suffix of a package name → Cust

[rename]
"<package>" = "NeoOs"  # real package name → Neo name
"<prefix>_" = "neo_"   # real module prefix → Neo prefix
"<ext>" = "NEOBAM"     # real file extension → Neo name (kind "neobam" in kb scan)
```

## `local.toml`

Not committed; copy `local.example.toml`.

```toml
[paths]
reference_package = "C:/path/to/the/reference/package"
autosar_specs = "C:/path/to/the/AUTOSAR/library"   # folders R4.0 … R25-11
```
