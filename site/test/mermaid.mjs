// Checks that Mermaid can read every diagram of the notes: each ```mermaid
// block of every .md file under the area folders (01_Hardware …
// 06_Product_Concepts: any top-level folder named NN_…) is read with the
// Mermaid of site/package.json (npm ci in site/ first). On the site a
// diagram Mermaid cannot read silently stays code; here it fails the check,
// named by file, line and number.
//
// Usage: node mermaid.mjs <repo root> [--bad <file.md>]...
// With --bad, every diagram of that file must be refused (a test of this
// check). Exits 1 on a failure.
//
// "Read" is what Mermaid does before it draws: mermaid.parse(), then the
// diagram's data compiled by its db's getters, which the renderer calls
// first. Some mistakes only show there: a colon in a Gantt task name parses,
// then getTasks() fails, and the site shows code. Drawing the SVG itself
// needs a browser and is not checked.
//
// Mermaid runs in Node without a DOM. Only its DOMPurify needs one: without
// a window it has no methods, and Mermaid calls them while it reads labels.
// They are filled in with stand-ins that keep the text as it is, which
// changes no parse result (the browser sanitises when it draws).
// Each diagram is also read as the site draws it, after mermaid-init.js has
// restyled it for a dark and a light theme.
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const bad = [];
for (let at = args.indexOf("--bad"); at >= 0; at = args.indexOf("--bad")) {
  bad.push(...args.splice(at, 2).slice(1));
}
const root = args[0] && path.resolve(args[0]);
if (!root || args.length > 1 || !fs.existsSync(root) || bad.some((file) => !file || !fs.existsSync(file))) {
  console.error("usage: node mermaid.mjs <repo root> [--bad <file.md>]...");
  process.exit(2);
}

// The same module instance Mermaid imports (site/node_modules).
const { default: DOMPurify } = await import("dompurify");
if (typeof DOMPurify.sanitize !== "function") {
  const keep = (text) => text;
  Object.assign(DOMPurify, {
    sanitize: keep,
    addHook() {}, removeHook() {}, removeHooks() {}, removeAllHooks() {},
    setConfig() {}, clearConfig() {}, isValidAttribute: () => true,
  });
}
const { default: mermaid } = await import("mermaid");
mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: "base", logLevel: "fatal" });

const here = path.dirname(fileURLToPath(import.meta.url));
const { version } = JSON.parse(fs.readFileSync(path.join(here, "../node_modules/mermaid/package.json"), "utf8"));

// The site's restyling (site/static/mermaid-init.js exports it to Node).
const init = { exports: {} };
vm.runInNewContext(fs.readFileSync(path.join(here, "../static/mermaid-init.js"), "utf8"), { module: init });
const { restyle } = init.exports;
const THEMES = [
  ["dark theme", { dark: true, panel: "#0b0b0b", text: "#d6d6d6" }],
  ["light theme", { dark: false, panel: "#f6f8fa", text: "#1f2328" }],
];

// Every .md under the area folders, in a stable order.
const byName = (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);
const files = [];
function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort(byName)) {
    if (entry.name.startsWith(".") || entry.name === "node_modules") continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full);
    else if (entry.name.endsWith(".md")) files.push(full);
  }
}
for (const entry of fs.readdirSync(root, { withFileTypes: true }).sort(byName)) {
  if (entry.isDirectory() && /^\d\d_/.test(entry.name)) walk(path.join(root, entry.name));
}
if (!files.length) {
  console.error(`no .md files under the area folders (NN_…) of ${root}`);
  process.exit(2);
}

// The fenced code blocks of a Markdown file whose info string starts with
// "mermaid", which mdBook turns into <code class="language-mermaid">:
// ``` or ~~~, three or more, also indented or in a block quote (the
// container's prefix is taken off each line). Other fences are skipped
// whole, so a mermaid fence shown inside one is not a diagram.
const OPEN = /^((?:[ \t]*>)*[ \t]*)(`{3,}|~{3,})(.*)$/;
function diagrams(text) {
  const lines = text.split(/\r?\n/);
  const found = [];
  for (let at = 0; at < lines.length; at++) {
    const open = OPEN.exec(lines[at]);
    if (!open || (open[2][0] === "`" && open[3].includes("`"))) continue;
    const [, prefix, fence, info] = open;
    const quotes = (prefix.match(/>/g) || []).length;
    const indent = prefix.replace(/^(?:[ \t]*>)*/, "").length;
    const close = new RegExp(`^(?:[ \\t]*>){${quotes}}[ \\t]*${fence[0]}{${fence.length},}[ \\t]*$`);
    const body = [];
    let end = at + 1;
    for (; end < lines.length && !close.test(lines[end]); end++) {
      let line = lines[end];
      for (let q = 0; q < quotes; q++) line = line.replace(/^[ \t]*>[ ]?/, "");
      body.push(line.replace(new RegExp(`^[ \\t]{0,${indent}}`), ""));
    }
    if (/^mermaid(\s|$)/i.test(info.trim())) found.push({ line: at + 1, source: body.join("\n") });
    at = end;
  }
  return found;
}

// Reads a diagram as Mermaid does before drawing; the reason it cannot, or null.
async function problem(source) {
  try {
    await mermaid.parse(source);
  } catch (error) {
    return String((error && error.message) || error);
  }
  const diagram = await mermaid.mermaidAPI.getDiagramFromText(source);
  const names = new Set();
  for (let at = diagram.db; at && at !== Object.prototype; at = Object.getPrototypeOf(at)) {
    for (const name of Object.getOwnPropertyNames(at)) names.add(name);
  }
  for (const name of names) {
    const getter = diagram.db[name];
    if (!/^get[A-Z]/.test(name) || typeof getter !== "function" || getter.length) continue;
    try {
      getter.call(diagram.db);
    } catch (error) {
      return `parses, but its data does not compile (${name}): ${(error && error.message) || error}`;
    }
  }
  return null;
}

// The diagrams of a file, each read as written and as restyled; the failures.
async function check(file, show) {
  const failures = [];
  const found = diagrams(fs.readFileSync(file, "utf8"));
  for (const [index, diagram] of found.entries()) {
    const tries = [["", diagram.source]];
    for (const [name, theme] of THEMES) {
      const styled = restyle(diagram.source, theme);
      if (styled !== diagram.source) tries.push([` as restyled for the ${name}`, styled]);
    }
    for (const [as, source] of tries) {
      const why = await problem(source);
      if (why === null) continue;
      const kind = diagram.source.trim().split(/\s/)[0] || "empty";
      failures.push({
        line: diagram.line,
        what: `${show}:${diagram.line}: diagram ${index + 1} of ${found.length} (${kind}) cannot be read${as}`,
        why: why.trim().split("\n").slice(0, 4).join("\n    "),
      });
      break;
    }
  }
  return { count: found.length, failures };
}

// Paths as given from the working folder, for GitHub's annotations.
const shown = (file) => path.relative(process.cwd(), file).split(path.sep).join("/");
let count = 0;
let failed = 0;
for (const file of files) {
  const result = await check(file, shown(file));
  count += result.count;
  for (const failure of result.failures) {
    console.log(`::error file=${shown(file)},line=${failure.line}::${failure.what}`);
    console.log(`    ${failure.why}`);
    failed++;
  }
}
console.log(`Mermaid ${version}: ${files.length} files, ${count} diagrams, ${failed} that cannot be read`);

// The check's own test: every diagram of a --bad file must be refused.
let missed = 0;
for (const file of bad) {
  const result = await check(file, shown(file));
  const refused = new Set(result.failures.map((failure) => failure.line));
  const all = diagrams(fs.readFileSync(file, "utf8"));
  for (const diagram of all.filter((diagram) => !refused.has(diagram.line))) {
    console.log(`::error file=${shown(file)},line=${diagram.line}::a known-bad diagram was read without error`);
    missed++;
  }
  console.log(`${shown(file)}: ${result.failures.length} of ${all.length} known-bad diagrams refused`);
  if (!all.length) {
    console.log(`::error file=${shown(file)}::no diagrams in a --bad file`);
    missed++;
  }
}
process.exit(failed || missed ? 1 : 0);
