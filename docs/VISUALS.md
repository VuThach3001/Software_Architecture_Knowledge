# Visual style guide

How notes in this repo use diagrams, images and layout. The rules come from studying how
popular public knowledge repositories make notes quick to scan; the file formats themselves
(Mermaid fences, `assets/` images, callouts, `<details>`) are defined in
[FORMAT.md](FORMAT.md), section "Diagrams and images".

## Diagram palette for AUTOSAR layers

| Layer | Fill |
|---|---|
| Application (SWCs) | `#cfe8ff` |
| RTE | `#ffe4b3` |
| Services | `#e6d9ff` |
| ECU abstraction | `#d9f2d9` |
| MCAL | `#ffd6d6` |
| Complex drivers | `#fff3b0` |
| OS | `#e0e0e0` |

Use these as Mermaid `classDef` fills so every layer diagram in the repo reads the same way.
Diagrams are always our own drawings: never copy figures from AUTOSAR specifications or from
the reference package.

## Research basis

Star counts verified via `gh api` on 2026-12-19. Observations come from the READMEs and sample pages; techniques are described in my own words.

| Repo | Stars | Visual devices | Notable technique |
|---|---|---|---|
| donnemartin/system-design-primer | 380,784 | One diagram per design step, comparison tables, a fixed step template, link-heavy index | Every worked solution follows the same skeleton (requirements → estimates → high-level design → core design → scale). You always know where to look. |
| kamranahmedse/developer-roadmap | 374,120 | Roadmaps as node-and-line charts, badges, short README | Each node is a topic. The chart is the navigation and the prose lives behind the nodes. |
| jwasham/coding-interview-university | 365,867 | Checkbox study plans, collapsible `<details>` blocks, long ordered outline | Progress is shown as `[ ]`/`[x]`. Optional material is folded away. |
| ByteByteGoHq/system-design-101 | 91,828 | One poster-style image per concept, a categorised index, very little prose | Each guide is one picture plus a few sentences. The picture carries the explanation. |
| mermaid-js/mermaid | 91,591 | 10 Mermaid blocks in the README (flowchart, sequence, Gantt, class, git graph…), GitHub alert blocks | Each syntax is shown as a tiny example with its rendered result right beside it. |
| karanpratapsingh/system-design | 47,490 | Chapters, a table of contents, editable `.excalidraw` sources kept in `diagrams/`, an image per concept | Diagram sources live in the repo beside the notes, so figures can be redrawn. |
| m3y54m/Embedded-Engineering-Roadmap | 14,178 | Centred roadmap images, 11 GitHub alert blocks, badges, grouped link lists | Few images, but each is placed at the start of a section as an overview. Callouts mark pitfalls and tips. |
| autoas/as (AUTOSAR-style OS/BSW) | 976 | Screenshots and a GIF of the tool UI, short tables | The GIF is used only for tool interaction, not for concepts. |
| nhivp/Awesome-Embedded | 9,443 | Plain curated link list, no diagrams | Counter-example: popular for its coverage, not its visuals. |

Findings from the search:
- The embedded and AUTOSAR learning repos I found are weak on visuals. Small note repos (`mytbk/firmware_notes`, 105 stars) are text only.
- AUTOSAR repos are code or tooling, not notes. Nothing popular combines AUTOSAR concepts with Mermaid or animation.
- That is an opening for us.
- Of the repos checked, only mermaid-js uses Mermaid heavily in its README. The big repos use images.
- I found no GIF-based concept explanations in the top repos. Animation is rare, so a few well-made animated SVGs will stand out.

## Rules for our notes

1. **Diagram first.** Open every flow or architecture note with one diagram before any prose. (system-design-101, primer)
2. **One concept, one picture.** Keep each diagram to a single idea, and caption it with one or two sentences. If it needs more, split the note. (system-design-101)
3. **Use a fixed skeleton.** Give every note of the same type the same headings, e.g. Purpose → Diagram → Flow steps → Pitfalls → Related. This makes pages scannable. (primer)
4. **Roadmap index pages.** Make each chapter index a Mermaid flowchart whose nodes link to the notes, so the diagram is the navigation. (developer-roadmap)
5. **Use Mermaid for structure, SVG for motion.**
   - Mermaid covers flowcharts, sequence diagrams, state machines and layer stacks.
   - Self-made animated SVG covers only the 3–5 hero concepts, such as a signal travelling through the layers or a task-scheduling timeline.
   - Both render without external hosting. (mermaid-js, plus the gap noted above)
6. **Use sequence diagrams for interactions.** Draw one whenever two or more modules exchange calls. Add `Note` lines for timing constraints. (mermaid-js)
7. **Draw timelines as Gantt or sequence diagrams.** Use them for scheduling and startup order, which is where an embedded reader gets lost. (mermaid-js)
8. **Make diagram sources part of the repo.** Keep SVGs in-repo with relative paths, and write them by hand so they stay editable text. No Imgur or CDN links, which break. (karanpratapsingh; primer's hosted images are the cautionary example)
9. **Use callouts sparingly.** Use only three kinds, `> [!NOTE]`, `> [!TIP]` and `> [!WARNING]`, and keep each to a few lines. (Embedded-Engineering-Roadmap, mermaid-js)
   - Check that the mdBook alerts preprocessor renders them, or the GitHub and site views will differ.
10. **Fold optional detail.** Put deep dives, long tables and derivations in `<details>`. The main page stays one screen of reading. (coding-interview-university)
11. **Use tables for comparisons.** Put alternatives, trade-offs and register or config lists in tables, not paragraphs. (primer)
12. **Show progress.** Each chapter page can carry a checklist of its notes with `[ ]` boxes, or a status badge per note (draft / reviewed). (coding-interview-university)
13. **Link, don't repeat.** End each note with a short "Related" list, and keep one canonical explanation per concept. Use a "connection map" Mermaid graph per chapter. (primer, roadmap)
14. **Keep the visual-to-text balance.** Aim for a diagram or table in roughly every screen of text. A run of more than about 25 lines of plain prose is a signal to add a figure. (system-design-101, primer)
15. **Keep animations restrained.** Make each loop short, add `prefers-reduced-motion` support, and make sure the first frame is meaningful as a still for GitHub and print. Reserve animation for flows that change over time. (gap in the existing repos; autoas shows that only tool demos get GIFs)
