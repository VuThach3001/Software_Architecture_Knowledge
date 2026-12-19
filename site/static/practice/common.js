// What the Today page (practice.js) and the note pages (../study.js) share:
// the practice records on this device, and the small, safe Markdown that
// shows a practice item.

// ---------------------------------------------------------------- storage

export const DB_NAME = "kb-practice";
export const STORES = ["events", "answers", "errors", "flags", "settings"];

// Opening creates the stores on the first visit, from either page, so the
// database is never left at its version without them.
function openDb() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, 1);
    request.onupgradeneeded = () => {
      for (const name of STORES) {
        if (!request.result.objectStoreNames.contains(name)) request.result.createObjectStore(name, { keyPath: "id" });
      }
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

let dbPromise;
function db() {
  dbPromise ||= openDb();
  return dbPromise;
}

export async function all(store) {
  const database = await db();
  return new Promise((resolve, reject) => {
    const request = database.transaction(store).objectStore(store).getAll();
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

export async function put(store, records) {
  const database = await db();
  return new Promise((resolve, reject) => {
    const transaction = database.transaction(store, "readwrite");
    for (const record of records) transaction.objectStore(store).put(record);
    transaction.oncomplete = () => resolve();
    transaction.onerror = () => reject(transaction.error);
  });
}

// ---------------------------------------------------------------- text

export const escape = (text) => String(text).replace(/[&<>"']/g, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[char]);

function math(tex, display) {
  if (globalThis.katex) {
    try {
      return globalThis.katex.renderToString(tex, { displayMode: display, throwOnError: false });
    } catch {
      // shown as written below
    }
  }
  return `<code>${escape(display ? `$$${tex}$$` : `$${tex}$`)}</code>`;
}

function inline(text) {
  return escape(text)
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
    .replace(/(^|[^*])\*([^*\s][^*]*)\*/g, "$1<em>$2</em>");
}

// A small, safe Markdown: paragraphs, lists, tables, bold, italic, code and
// $math$ (a prompt, an answer, a card's back). Everything is escaped first;
// no HTML from the text gets through.
export function markdown(source) {
  const maths = [];
  const text = String(source || "").replace(/\$\$([\s\S]+?)\$\$|\$([^$\n]+?)\$/g, (_, block, span) => {
    maths.push(block !== undefined ? math(block.trim(), true) : math(span, false));
    return `\u0000${maths.length - 1}\u0000`;
  });
  const out = [];
  let list = null;
  let table = null;
  let paragraph = [];
  const flush = () => {
    if (paragraph.length) out.push(`<p>${paragraph.map(inline).join("<br>")}</p>`);
    paragraph = [];
    if (list) out.push(`<${list.tag}>${list.items.map((item) => `<li>${inline(item)}</li>`).join("")}</${list.tag}>`);
    list = null;
    if (table) {
      // The separator row: every cell is dashes, with colons for alignment.
      const [head, ...body] = table.filter((row) => !row.every((cell) => /^\s*:?-{3,}:?\s*$/.test(cell)));
      const cells = (row, tag) => `<tr>${row.map((cell) => `<${tag}>${inline(cell.trim())}</${tag}>`).join("")}</tr>`;
      if (head) out.push(`<table><thead>${cells(head, "th")}</thead><tbody>${body.map((row) => cells(row, "td")).join("")}</tbody></table>`);
    }
    table = null;
  };
  for (const line of text.split(/\r?\n/)) {
    const bullet = line.match(/^\s*[-*]\s+(.*)$/);
    const numbered = line.match(/^\s*\d+[.)]\s+(.*)$/);
    if (/^\s*\|.*\|\s*$/.test(line)) {
      if (!table) flush();
      table ||= [];
      table.push(line.trim().replace(/^\||\|$/g, "").split("|"));
    } else if (bullet || numbered) {
      const tag = bullet ? "ul" : "ol";
      if (!list || list.tag !== tag) {
        flush();
        list = { tag, items: [] };
      }
      list.items.push((bullet || numbered)[1]);
    } else if (!line.trim()) {
      flush();
    } else if (list && /^\s{2,}/.test(line)) {
      list.items[list.items.length - 1] += ` ${line.trim()}`;
    } else {
      if (list || table) flush();
      paragraph.push(line.trim());
    }
  }
  flush();
  return out.join("\n").replace(/\u0000(\d+)\u0000/g, (_, index) => maths[Number(index)]);
}

// One line of Markdown, without the paragraph around it (options, rubric points).
export const markdownLine = (text) => markdown(text).replace(/^<p>([\s\S]*)<\/p>$/, "$1");

// Fisher–Yates with a seed from the item id and the day: the order is
// shuffled (some decks always put the answer first) but stays the same if
// the page is reloaded the same day.
export function shuffled(length, seedText) {
  let seed = 2166136261;
  for (const char of seedText) seed = Math.imul(seed ^ char.charCodeAt(0), 16777619) >>> 0;
  const random = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 4294967296;
  };
  const order = [...Array(length).keys()];
  for (let index = length - 1; index > 0; index--) {
    const other = Math.floor(random() * (index + 1));
    [order[index], order[other]] = [order[other], order[index]];
  }
  return order;
}

// ---------------------------------------------------------------- key phrases

export const STOPWORDS = new Set(
  ("the a an of and or not no to in on at by for from with without as is are was were be been being it its this that these those " +
    "there their they them then than so such if when while which who whom whose what why how where can could may might must shall should " +
    "will would do does did done has have had into onto over under about after before between through during each every all any some " +
    "one both either neither only also just very more most less other same own here per via vs etc")
    .split(" "),
);
/// Words of the task, not of the subject: a phrase never runs across one.
export const TASK_WORDS = new RegExp(
  `(?<![\\p{L}\\p{N}])(?:${["explain", "describe", "compare", "list", "name", "state", "give", "show", "example", "question", "answer", "note", "summary", "slide", "slides"].join("|")})(?![\\p{L}\\p{N}])`,
  "gu",
);

/// The phrases of an item's answer to look for in its note: runs of two to
/// four words that neither start nor end with a small word, and single
/// terms of six letters or more (shorter words say little on their own).
/// With `fromPrompt`, the phrases of the question instead (for an item whose
/// answer is only a number, or whose answer's words are not in the note).
export function keyPhrases(item, fromPrompt = false) {
  const sources = fromPrompt ? [item.prompt] : [item.model_answer, ...(item.rubric || []), item.explanation, item.hint, item.back];
  if (!fromPrompt && item.type === "mcq" && item.options) sources.push(item.options[item.answer]);
  const text = sources
    .filter(Boolean)
    .join("\n")
    .normalize("NFC")
    .toLowerCase()
    .replace(/\$\$[\s\S]*?\$\$|\$[^$\n]*\$/g, "\n")
    .replace(TASK_WORDS, "\n");
  const phrases = new Set();
  for (const chunk of text.split(/[^\p{L}\p{N}\s-]|\n/u)) {
    const words = chunk.split(/\s+/).filter((word) => /[\p{L}\p{N}]/u.test(word));
    for (let size = 4; size >= 2; size--) {
      for (let at = 0; at + size <= words.length; at++) {
        const run = words.slice(at, at + size);
        if (!STOPWORDS.has(run[0]) && !STOPWORDS.has(run[size - 1])) phrases.add(run.join(" "));
      }
    }
    for (const word of words) if (/^[a-z][a-z0-9-]{5,}$/.test(word) && !STOPWORDS.has(word)) phrases.add(word);
  }
  return [...phrases];
}

export const edge = (pattern) => new RegExp(`(?<![\\p{L}\\p{N}])(?:${pattern})(?![\\p{L}\\p{N}])`, "giu");

export const phrasePattern = (phrases) =>
  phrases
    .sort((a, b) => b.length - a.length)
    .map((phrase) => phrase.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/ /g, "\\s+"))
    .join("|");

