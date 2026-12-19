// Tests the Today page's own logic (practice.js) and the data it reads,
// in Node: the scheduler (WebAssembly) plans from the site's questions.json,
// and the checking and Markdown helpers behave. Usage: node practice.mjs <book>
// (the fixture's built site: site/test/README.md).
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const book = path.resolve(process.argv[2]);
const dir = path.join(book, "practice");
globalThis.KB_PRACTICE_NO_START = true;
const page = await import(pathToFileURL(path.join(dir, "practice.js")));
const { loadScheduler } = await import(pathToFileURL(path.join(dir, "sched.js")));

// questions.json: reviewed items only (the draft item stays off), the
// glossary's terms as cards, with what the page shows.
const data = JSON.parse(fs.readFileSync(path.join(dir, "questions.json"), "utf8"));
const ids = data.items.map((item) => item.id);
assert.deepEqual(
  [...ids].sort(),
  ["atlas-system-services-q-0001", "glossary-bsw", "glossary-os", "make-cmake-q-0001", "make-cmake-q-0002", "make-cmake-q-0003", "make-cmake-q-0004"],
);
assert.equal(new Set(ids).size, ids.length, "each item once");
const item = (id) => data.items.find((entry) => entry.id === id);
const [mcq, card, numeric, written, os] = ["make-cmake-q-0001", "make-cmake-q-0002", "make-cmake-q-0003", "make-cmake-q-0004", "glossary-os"].map(item);
assert.equal(mcq.options[mcq.answer], "When a prerequisite is newer than it");
assert.equal(card.type, "card");
assert.equal(card.back, "Generated file groups and option files.");
assert.deepEqual([numeric.answer, numeric.answer_unit], [10, "s"]);
assert.equal(written.rubric.length, 3);
assert.deepEqual([os.type, os.unit, os.note, os.prompt], ["card", "glossary", "glossary", "OS"]);
assert.match(os.back, /Operating System[\s\S]*Schedules tasks/);
// Units are topics, by name, and the glossary is one of them.
const unit = (code) => data.units.find((entry) => entry.code === code);
assert.equal(unit("make-cmake")?.name, "Make / CMake");
assert.equal(unit("glossary")?.name, "Glossary");
assert.ok(unit("atlas-system-services"), "the atlas topic is a unit");
for (const entry of data.items) {
  assert.ok(unit(entry.unit), `the unit of ${entry.id} is listed`);
  const note = data.notes[entry.note];
  assert.ok(note && fs.existsSync(path.join(book, note.page)), `the note page of ${entry.id} is built`);
  assert.equal(note.unit, entry.unit, `${entry.id} and its note are of one topic`);
}
assert.equal(data.notes["make-cmake-n-01-dependency-driven-builds"].page, "02_Software/05_Build-System/02_Make-CMake/01_dependency_driven_builds.html");
assert.equal(data.notes.glossary.page, "glossary.html");

// The scheduler plans the first day from the site's data, cards included
// (half a minute each).
const scheduler = await loadScheduler(fs.readFileSync(path.join(dir, "kb_sched.wasm")));
const plan = scheduler.plan({
  today: "2026-12-14",
  items: data.items.map(({ id, unit, note, type }) => ({ id, unit, note, type })),
  units: data.units.map((entry) => ({ code: entry.code, weight: entry.weight ?? 1 })),
  events: [{ item: "make-cmake-q-0001", at: "2026-12-14T08:00:00+07:00", rating: 3 }],
  config: { minutes: 35, max_new: 20, written_per_day: 1 },
});
assert.equal(plan.done, 1, "what was practised today counts");
assert.deepEqual(plan.items.map((entry) => entry.id).sort(), ids.filter((id) => id !== "make-cmake-q-0001").sort());
assert.ok(plan.items.every((entry) => entry.next.length === 4));
// 4 cards × 0.5 + numeric 3 + written 15; the MCQ done today is 1.
assert.equal(plan.minutes, 20);
assert.equal(plan.done_minutes, 1);
const cards = scheduler.plan({
  today: "2026-12-14",
  items: data.items.filter((entry) => entry.unit === "glossary").map(({ id, unit, note, type }) => ({ id, unit, note, type })),
  units: [{ code: "glossary", weight: 1 }],
  events: [],
  config: { minutes: 1, max_new: 20, written_per_day: 1 },
});
assert.equal(cards.items.length, 2, "two cards in a minute");

// Numeric answers: 2% by default, comma decimals, the unit checked apart.
assert.deepEqual(page.checkNumeric(numeric, "10", "s"), { valueRight: true, unitRight: true });
assert.deepEqual(page.checkNumeric(numeric, "10,1", " s "), { valueRight: true, unitRight: true });
assert.deepEqual(page.checkNumeric(numeric, "10.5", "s"), { valueRight: false, unitRight: true });
assert.deepEqual(page.checkNumeric(numeric, "10", "ms"), { valueRight: true, unitRight: false });
assert.deepEqual(page.checkNumeric({ answer: 0, abs_tolerance: 0.01 }, "0.005", ""), { valueRight: true, unitRight: true });
assert.deepEqual(page.checkNumeric({ answer: 256, abs_tolerance: 0, tolerance: 0 }, "256", ""), { valueRight: true, unitRight: true });
assert.deepEqual(page.checkNumeric({ answer: 256, abs_tolerance: 0, tolerance: 0 }, "255", ""), { valueRight: false, unitRight: true }, "abs_tolerance 0: exactly");

// Shuffled options: a permutation, the same for the same seed.
const order = page.shuffled(4, "make-cmake-q-00012026-12-14");
assert.deepEqual([...order].sort(), [0, 1, 2, 3]);
assert.deepEqual(page.shuffled(4, "make-cmake-q-00012026-12-14"), order);
const firsts = new Set(Array.from({ length: 40 }, (_, index) => page.shuffled(4, `seed${index}`)[0]));
assert.equal(firsts.size, 4, "every option comes first for some seed");

// Markdown: escaped, lists and bold, math kept apart; a card's back too.
const html = page.markdown("Both **fewer objects** and:\n\n- a smaller link;\n- a faster build.\n\n<script>alert(1)</script> $T_c$");
assert.match(html, /<strong>fewer objects<\/strong>/);
assert.match(html, /<ul><li>a smaller link;<\/li><li>a faster build.<\/li><\/ul>/);
assert.ok(!html.includes("<script>"), "HTML in the text is escaped");
assert.match(html, /T_c/);
assert.match(page.markdown("| a | b |\n|---|---|\n| 1 | 2 |"), /<table><thead><tr><th>a<\/th><th>b<\/th><\/tr><\/thead><tbody><tr><td>1<\/td><td>2<\/td><\/tr><\/tbody><\/table>/);
assert.match(page.markdown(os.back), /^<p><strong>Operating System<\/strong><\/p>/);

// Local time with the offset, read by the scheduler as the local day.
assert.match(page.localTime(new Date(2026, 11, 14, 23, 30)), /^2026-12-14T23:30:00[+-]\d\d:\d\d$/);

// Sync: a stored record goes to the Worker without its sync mark, and comes
// back marked as already pushed.
const stored = { id: "make-cmake-q-0001|2026-12-14T08:00:00.120+07:00|3", item: "make-cmake-q-0001", at: "2026-12-14T08:00:00.120+07:00", rating: 3, pushed: false };
const record = page.toRecord("events", stored);
assert.deepEqual(record, { kind: "event", id: stored.id, body: { item: "make-cmake-q-0001", at: "2026-12-14T08:00:00.120+07:00", rating: 3 } });
assert.ok(page.sendable(record));
assert.ok(page.sendable(page.toRecord("events", { ...stored, id: "glossary-os|x|3", item: "glossary-os" })), "a glossary card syncs");
assert.deepEqual(page.fromRecord({ seq: 7, ...record }), { store: "events", row: { ...record.body, id: stored.id, pushed: true } });
assert.equal(page.fromRecord({ seq: 8, kind: "note", id: "x", body: {} }), null, "unknown kinds are left out");
assert.equal(page.toRecord("flags", { id: "make-cmake-q-0002", item: "make-cmake-q-0002", at: "2026-12-14T08:00:00+07:00", reason: "wrong" }).kind, "flag");
// What the Worker would refuse stays on this device instead of blocking every push.
assert.ok(!page.sendable({ ...record, body: { ...record.body, rating: 5 } }));
assert.ok(!page.sendable({ ...record, body: { ...record.body, item: "Q 1" } }));
assert.ok(!page.sendable({ ...record, body: { ...record.body, at: "14/12/2026" } }));
assert.ok(!page.sendable({ kind: "answer", id: "a", body: { item: "q-1", at: "2026-12-14", text: "x".repeat(20 * 1024) } }));
assert.ok(page.sendable({ kind: "answer", id: "a", body: { item: "q-1", at: "2026-12-14", text: "First, the headers…" } }));
// A lone surrogate (which the Worker's JSON parser refuses) stays on this device.
assert.ok(!page.sendable({ kind: "answer", id: "a", body: { item: "q-1", at: "2026-12-14", text: "a\ud800b" } }));
assert.ok(page.sendable({ kind: "answer", id: "a", body: { item: "q-1", at: "2026-12-14", text: "😀" } }));
// Pushes stay under the Worker's limits: 500 records and well under 1 MB.
const answer = (index, size) => ({ kind: "answer", id: `q-1|${index}`, body: { item: "q-1", at: "2026-12-14", text: "x".repeat(size) } });
assert.deepEqual(page.batches(Array.from({ length: 1200 }, (_, index) => answer(index, 10))).map((batch) => batch.length), [500, 500, 200]);
const big = page.batches(Array.from({ length: 100 }, (_, index) => answer(index, 19000)));
assert.ok(big.length > 2 && big.every((batch) => new TextEncoder().encode(JSON.stringify({ records: batch })).length < 1024 * 1024));
assert.equal(big.flat().length, 100);
// Settings from another device are taken only when newer.
const theirs = { kind: "settings", id: "settings", body: { changed_at: "2026-12-14T03:00:00.000Z", minutes: 90, units: { "make-cmake": { exam: "2026-12-20" } } } };
assert.equal(page.newerSettings(theirs, "2026-12-14T04:00:00.000Z"), null);
assert.equal(page.newerSettings(theirs, "2026-12-14T03:00:00.000Z"), null);
const taken = page.newerSettings(theirs, "");
assert.equal(taken.minutes, 90);
assert.equal(taken.max_new, 20, "missing numbers keep the defaults");
assert.equal(taken.units["make-cmake"].exam, "2026-12-20");
assert.ok(!("changed_at" in taken));

// The start screen's block bars and its target-date countdown.
const cells = (text) => text.replace(/<[^>]+>/g, "");
assert.equal(cells(page.bar(0.25, 8)), "██░░░░░░");
assert.equal(cells(page.bar(0, 4)), "░░░░");
assert.equal(cells(page.bar(1.5, 4)), "████", "a share over 1 fills the bar");
assert.equal(cells(page.bar(undefined, 3)), "░░░");
assert.equal(page.daysBetween("2026-12-14", "2026-12-20"), 6);
assert.equal(page.daysBetween("2026-12-31", "2027-01-01"), 1);
assert.equal(page.daysBetween("2026-12-20", "2026-12-20"), 0);

// The phrases highlighted in a note when its question's time is up: runs of
// two to four words not starting or ending with a small word, single terms
// of six letters or more, no math, no words of the task.
const phrases = page.keyPhrases({
  type: "written",
  model_answer: "Make compares modification times, $T \\approx n$ not sizes. It is called an incremental build.",
  rubric: ["Explain the dependency graph"],
});
for (const wanted of ["make compares modification times", "modification times", "incremental build", "dependency graph", "incremental"]) assert.ok(phrases.includes(wanted), wanted);
for (const unwanted of ["times not", "not sizes", "approx", "explain the dependency", "the dependency graph", "build"]) assert.ok(!phrases.includes(unwanted), unwanted);
assert.deepEqual(page.keyPhrases({ type: "numeric", prompt: "How long does the incremental build take?" }, true).sort(), ["build take", "incremental", "incremental build", "incremental build take", "long does the incremental"].sort());
assert.deepEqual(page.keyPhrases({ type: "mcq", options: ["Bash", "A newer prerequisite"], answer: 1 }), ["newer prerequisite", "prerequisite"]);
assert.deepEqual(page.keyPhrases({ type: "written", rubric: ["Describe the build framework"] }), ["build framework", "framework"]);
// A card's phrases come from its back.
const back = page.keyPhrases({ type: "card", prompt: "OS", back: "**Operating System**\n\nSchedules tasks and interrupts." });
for (const wanted of ["operating system", "schedules tasks", "interrupts"]) assert.ok(back.includes(wanted), wanted);
assert.ok(!back.includes("os"));
// Ranking: phrases not in the note or in it too often are dropped; longer,
// rarer and rubric phrases come first.
const noteText = "Dependency files list headers. Make compares modification times. Modification times decide the rebuild; modification times are kept by the file system. " + "target ".repeat(9);
assert.deepEqual(page.rankPhrases(["target", "modification times", "dependency files list", "not there"], noteText), ["dependency files list", "modification times"]);
assert.deepEqual(page.rankPhrases(["modification times", "headers"], noteText, new Set(["modification times"])), ["modification times", "headers"]);
assert.deepEqual(page.rankPhrases(["modification times", "headers"], noteText), ["headers", "modification times"]);
assert.equal(page.rankPhrases(["modification times", "headers"], noteText, new Set(), 1).length, 1);

console.log(`practice page: ok (${data.items.length} items, plan of ${plan.items.length})`);
