// Checks the pages kb builds from the test fixture against what the site's
// scripts and styles expect of them (study.js, kb.css, practice.js): the
// note pages cut into the steps study.js plans, the topic page's path, the
// roadmap's chips, the atlas, the glossary and the home page.
// Usage: node site/test/pages.mjs <book> [--drafts]
// <book> is the fixture's built site (site/test/README.md); --drafts when it
// was built with `kb build --drafts`. Exits 1 on the first miss.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
import vm from "node:vm";

const book = path.resolve(process.argv[2]);
const drafts = process.argv.includes("--drafts");
const study = await import(pathToFileURL(path.join(book, "study.js")));
const data = JSON.parse(fs.readFileSync(path.join(book, "practice", "questions.json"), "utf8"));
const read = (page) => {
  const file = path.join(book, page);
  assert.ok(fs.existsSync(file), `${page} is built`);
  return fs.readFileSync(file, "utf8");
};
const text = (html) => html.replace(/<[^>]+>/g, "").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&#39;|&#x27;/g, "'").replace(/&quot;/g, '"');

/// The top elements of a page's <main>, as study.js reads them: { tag,
/// text, cls, html }. A small scanner of tags, enough for mdBook's output.
function blocks(html) {
  const main = html.match(/<main\b[^>]*>([\s\S]*)<\/main>/);
  assert.ok(main, "the page has a <main>");
  const body = main[1];
  const VOID = new Set(["area", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "wbr"]);
  const out = [];
  let depth = 0;
  let open = null;
  for (const match of body.matchAll(/<!--[\s\S]*?-->|<(\/?)([a-zA-Z][a-zA-Z0-9-]*)\b([^>]*?)(\/?)>/g)) {
    if (!match[2]) continue;
    const [whole, closing, name, attributes, selfClosing] = match;
    const tag = name.toLowerCase();
    if (closing) {
      depth--;
      if (depth === 0 && open) {
        const outer = body.slice(open.start, match.index + whole.length);
        out.push({ tag: open.tag.toUpperCase(), text: text(outer), cls: open.cls, html: outer });
        open = null;
      }
    } else if (VOID.has(tag) || selfClosing) {
      if (depth === 0) out.push({ tag: tag.toUpperCase(), text: "", cls: [], html: whole });
    } else {
      if (depth === 0) open = { tag, start: match.index, cls: (attributes.match(/\bclass="([^"]*)"/)?.[1] || "").split(/\s+/).filter(Boolean) };
      depth++;
    }
  }
  return out;
}

/// A note page: the title, the cue column, the parts and the summary as
/// study.js cuts them, the sources last in <main>.
function note(page, id, unit, parts) {
  const html = read(page);
  const top = blocks(html);
  assert.equal(top[0].tag, "H1", `${page}: the title first`);
  const last = top[top.length - 1];
  assert.ok(last.cls.includes("kb-sources"), `${page}: the sources last in <main>`);
  assert.match(last.html, new RegExp(`data-note="${id}"`));
  assert.match(last.html, new RegExp(`data-unit="${unit}"`));
  assert.match(last.text, /^Sources:/);
  assert.equal(top[top.length - 2].tag, "HR", `${page}: a rule before the sources`);
  const plan = study.planSteps(top);
  assert.ok(plan, `${page}: has steps`);
  assert.deepEqual(
    plan.steps.map((step) => [step.kind, step.title.trim()]),
    [["cue", "Cue Column"], ...parts.map((part) => ["content", part]), ["summary", "Summary Section"]],
    `${page}: its steps`,
  );
  return { html, top, plan };
}

// The reviewed note: four parts, a #### inside part 2, math, the web link
// kept and the link to a PDF of the topic's resources turned into text.
const make = data.notes["make-cmake-n-01-dependency-driven-builds"];
assert.ok(make, "the reviewed note is in questions.json");
const one = note(make.page, "make-cmake-n-01-dependency-driven-builds", "make-cmake", ["1. Essence", "2. In the Reference Package", "3. Worked Example", "4. Elsewhere"]);
assert.match(one.top[0].text, /Dependency-driven builds/);
assert.ok(!one.top.some((block) => block.tag === "BLOCKQUOTE" && /Draft, not reviewed/.test(block.text)), "a reviewed note has no draft notice");
assert.ok(one.plan.steps[2].blocks.some((index) => one.top[index].tag === "H4" && /Where the lists live/.test(one.top[index].text)), "the #### stays in its part");
assert.match(one.html, /class="katex/, "math is rendered");
assert.match(one.html, /href="https:\/\/www\.gnu\.org\/software\/make\/manual\/"/);
assert.ok(!/href="[^"]*vendor-slides\.pdf"/.test(one.html), "no link to a resource file");
assert.match(text(one.html), /vendor slides/);
// Diagrams, images, callouts and folded detail.
assert.match(one.html, /<pre><code class="language-mermaid">flowchart LR/, "a Mermaid block, drawn in the browser");
assert.ok(fs.existsSync(path.join(book, "mermaid-init.js")), "the script that draws the diagrams");
if (process.env.KB_NEEDS_MERMAID) assert.ok(fs.existsSync(path.join(book, "mermaid", "mermaid.min.js")), "Mermaid, copied by kb build");
// The site's diagram style: in a dark theme a box the note fills gets the
// dark panel, light text and the fill's hue, saturated, as its border; in a light theme it
// keeps the fill and gets contrasting text.
const mermaidInit = { exports: {} };
vm.runInNewContext(fs.readFileSync(path.join(book, "mermaid-init.js"), "utf8"), { module: mermaidInit });
const { restyle } = mermaidInit.exports;
const source = "flowchart LR\n  classDef base fill:#e0e0e0,stroke:#666,stroke-width:2px\n  style X fill:#123;\n  classDef own fill:#fff,color:#333\n  classDef line stroke:#000";
assert.equal(
  restyle(source, { dark: true, panel: "#0b0b0b", text: "#d6d6d6" }),
  "flowchart LR\n  classDef base fill:#0b0b0b,stroke:#9e9e9e,color:#d6d6d6,stroke-width:2px\n  style X fill:#0b0b0b,stroke:#5f9edd,color:#d6d6d6;\n\
  classDef own fill:#0b0b0b,stroke:#9e9e9e,color:#d6d6d6\n  classDef line stroke:#000",
);
assert.equal(
  restyle(source, { dark: false, panel: "#f6f8fa", text: "#1f2328" }),
  "flowchart LR\n  classDef base fill:#e0e0e0,stroke:#666,stroke-width:2px,color:#1f2328\n  style X fill:#123,color:#f0f0f0;\n\
  classDef own fill:#fff,color:#333\n  classDef line stroke:#000",
);
assert.match(one.html, /<div class="kb-callout kb-callout-tip">\s*<p class="kb-callout-title">Tip<\/p>/, "a GitHub alert as a callout");
assert.ok(!one.html.includes("[!TIP]"), "no alert marker left");
assert.match(one.html, /<details>\s*<summary>Why the image is linked again<\/summary>/);
const image = one.html.match(/<img src="(assets\/01_dependency_driven_builds-rebuild\.svg)"/);
assert.ok(image, "the note's image");
assert.ok(fs.existsSync(path.join(book, path.dirname(make.page), image[1])), "the image is copied beside the page");

// The package page: nine #### headings inside part 2, no part 3.
const neoos = data.notes["atlas-system-services-n-07-neoos"];
assert.ok(neoos, "the package page is in questions.json");
const pkg = note(neoos.page, "atlas-system-services-n-07-neoos", "atlas-system-services", ["1. Essence", "2. In the Reference Package", "4. Elsewhere"]);
assert.equal(pkg.plan.steps[2].blocks.filter((index) => pkg.top[index].tag === "H4").length, 9);

// The draft note: only in a --drafts build, marked in its title and with
// the notice on top.
const folder = path.dirname(make.page);
const draft = path.join(folder, "02_generated_file_lists.html");
if (drafts) {
  const page = note(draft, "make-cmake-n-02-generated-file-lists", "make-cmake", ["1. Essence", "2. In the Reference Package", "4. Elsewhere"]);
  assert.match(page.top[0].text, /\(draft\)/);
  assert.deepEqual(page.plan.head.map((index) => page.top[index].tag), ["H1", "BLOCKQUOTE"]);
  assert.match(page.top[1].text, /Draft, not reviewed\./);
} else {
  assert.ok(!fs.existsSync(path.join(book, draft)), "no draft note in a published build");
}

// The topic page: the box study.js fills, the path of its notes, the
// planned ones after it, then the topic's README.
const topic = read(path.join(folder, "index.html"));
assert.match(topic, /<div class="kb-course" data-unit="make-cmake"><\/div>/);
const path_ = topic.match(/<ol class="kb-path">([\s\S]*?)<\/ol>/);
assert.ok(path_, "the topic page has a path");
const nodes = [...path_[1].matchAll(/<li class="kb-node" data-note="([^"]+)" data-items="(\d+)"><a href="([^"]+)">/g)].map((match) => match.slice(1));
assert.deepEqual(nodes[0], ["make-cmake-n-01-dependency-driven-builds", "4", "01_dependency_driven_builds.html"]);
assert.equal(nodes.length, drafts ? 2 : 1, "the draft note is on the path only in a --drafts build");
assert.match(path_[1], /<span class="kb-num">01<\/span><span class="kb-body"><span class="kb-title">Dependency-driven builds<\/span><span class="kb-meta">/);
const planned = topic.match(/<ul class="kb-planned">([\s\S]*?)<\/ul>/);
assert.ok(planned && /toolchain/i.test(planned[1]), "a planned note without a file is listed");
assert.ok(topic.indexOf("kb-planned") > topic.indexOf("kb-path"), "planned notes after the path");
assert.match(text(topic), /Overview[\s\S]*Dependency-driven builds, and the generated file lists/);

// The roadmap: a zone per zone id, a chip per topic with its priority.
const roadmap = read("roadmap.html");
assert.match(roadmap, /<div class="kb-roadmap">/);
assert.match(roadmap, /<section class="kb-zone" data-zone="software">\s*<div class="kb-zone-title">Software<\/div>/);
assert.match(roadmap, /<section class="kb-zone" data-zone="advanced">/);
assert.match(roadmap, /<div class="kb-group">\s*<div class="kb-group-title">Build System<\/div>\s*<div class="kb-chips">/);
const chip = (id) => roadmap.match(new RegExp(`<a class="kb-chip ([^"]*)" data-topic="${id}" href="([^"]+)">`))?.slice(1);
const [makeClasses, makeHref] = chip("make-cmake") || [];
assert.ok(makeClasses, "a chip for make-cmake");
for (const name of ["kb-required", "kb-linked"]) assert.ok(makeClasses.split(" ").includes(name), `make-cmake is ${name}`);
assert.equal(makeHref, "02_Software/05_Build-System/02_Make-CMake/index.html");
assert.match(roadmap, /data-topic="make-cmake"[^>]*>Make \/ CMake<span class="kb-chip-notes">\d+<\/span><\/a>/);
const cmake = roadmap.match(/class="kb-chip ([^"]*)" data-topic="cmake"/)?.[1].split(" ") || [];
for (const name of ["kb-optional", "kb-nested"]) assert.ok(cmake.includes(name), `cmake is ${name}`);
const atlasChip = roadmap.match(/class="kb-chip ([^"]*)" data-topic="atlas-system-services"/)?.[1].split(" ") || [];
assert.ok(atlasChip.includes("kb-recommended"), "the atlas topic is recommended");

// The atlas and the glossary.
assert.match(read("atlas.html"), /<table class="kb-atlas">[\s\S]*NeoOs/);
const glossary = read("glossary.html");
assert.match(glossary, /<table class="kb-glossary">/);
for (const term of ["OS", "BSW", "Operating System", "Basic Software"]) assert.ok(text(glossary).includes(term), `the glossary has ${term}`);

// The home page: its links and counts.
const home = read("index.html");
const links = home.match(/<div class="kb-home-links">([\s\S]*?)<\/div>/);
assert.ok(links, "the home page has its links");
for (const href of ["practice/index.html", "roadmap.html", "atlas.html", "glossary.html"]) assert.match(links[1], new RegExp(`href="${href.replace(".", "\\.")}"`), `the home page links to ${href}`);
assert.match(home, /<div class="kb-stats">/);

// The site's own scripts and pages are in English.
for (const file of ["study.js", "themes.js", "practice/practice.js", "practice/common.js", "practice/index.html"]) {
  const lines = fs.readFileSync(path.join(book, file), "utf8").split("\n");
  // Vietnamese letters: a breve, a/e/o circumflex, d stroke, o/u horn (both
  // cases), and the letters with a tone mark (U+1EA0 to U+1EF9).
  const found = lines.findIndex((line) => /[\u0102\u0103\u00C2\u00E2\u0110\u0111\u00CA\u00EA\u00D4\u00F4\u01A0\u01A1\u01AF\u01B0\u1EA0-\u1EF9]/.test(line));
  assert.equal(found, -1, `${file}:${found + 1} is not in English`);
}

console.log(`pages: ok (${drafts ? "drafts" : "published"} build)`);
