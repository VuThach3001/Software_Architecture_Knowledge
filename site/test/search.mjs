// Runs mdBook's own search code (elasticlunr and the search index of a
// built site) under Node, and checks which queries find which pages.
// Usage: node site/test/search.mjs <book> ["<query> => <page prefix>"]…
// "<query> => -" means the query must find nothing. Without queries, it
// checks the fixture's site (site/test/README.md): an English word of its
// reviewed note finds that note. The site is English and mdBook's own index
// is used as built.
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";

const book = process.argv[2];
const find = (pattern) => {
  const name = fs.readdirSync(book).find((file) => pattern.test(file));
  if (!name) throw new Error(`no file like ${pattern} in ${book}`);
  return path.join(book, name);
};
const context = { console, search: {} };
context.window = context;
context.self = context;
vm.createContext(context);
vm.runInContext(fs.readFileSync(find(/^elasticlunr.*\.js$/), "utf8"), context);
vm.runInContext(fs.readFileSync(find(/^searchindex.*\.js$/), "utf8"), context);
const config = context.window.search;
const index = context.elasticlunr.Index.load(config.index);

// Like mdBook's searcher.js: a query, the index's own search options.
const search = (query) => index.search(query, config.search_options).map((hit) => config.doc_urls[hit.ref]);

const FIXTURE = ["prerequisite => 02_Software/05_Build-System/02_Make-CMake/01_dependency_driven_builds.html"];
const expected = process.argv.length > 3 ? process.argv.slice(3) : FIXTURE;
let failed = 0;
for (const line of expected) {
  const [query, page] = line.split("=>").map((part) => part.trim());
  const pages = search(query);
  // "query => -" means the query must find nothing.
  const found = page === "-" ? pages.length === 0 : pages.some((url) => url.startsWith(page));
  console.log(`${found ? "ok  " : "MISS"} ${JSON.stringify(query)} -> ${pages.slice(0, 3).join(", ") || "(nothing)"}`);
  if (!found) failed += 1;
}
if (failed) {
  console.error(`${failed} of ${expected.length} queries did not find their page`);
  process.exit(1);
}
