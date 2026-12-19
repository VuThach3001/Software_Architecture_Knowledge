// Checks that every relative link in the built site's pages leads to a
// file of the site. Usage: node links.mjs <book folder>. Exits 1 on a miss.
import fs from "node:fs";
import path from "node:path";

// Resolved, so the root check below also holds for a path written with `/` on Windows.
const book = path.resolve(process.argv[2]);
const pages = [];
(function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full);
    else if (entry.name.endsWith(".html")) pages.push(full);
  }
})(book);

let broken = 0;
for (const page of pages) {
  // 404.html links from the site root (its <base>); print.html repeats the rest.
  if (["404.html", "print.html"].includes(path.basename(page)) && path.dirname(page) === book) continue;
  const html = fs.readFileSync(page, "utf8");
  for (const [, href] of html.matchAll(/\shref="([^"]*)"/g)) {
    if (/^([a-z]+:|#|\/\/)/i.test(href) || href === "") continue;
    const file = decodeURIComponent(href.split("#")[0].split("?")[0]);
    if (!file) continue;
    const target = path.resolve(path.dirname(page), file);
    const exists = fs.existsSync(target) && (fs.statSync(target).isFile() || fs.existsSync(path.join(target, "index.html")));
    if (!exists) {
      console.log(`broken: ${path.relative(book, page)} -> ${href}`);
      broken++;
    }
  }
}
console.log(`${pages.length} pages, ${broken} broken links`);
process.exit(broken ? 1 : 0);
