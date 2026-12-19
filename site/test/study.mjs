// Tests the logic of study.js (a topic's path, a note's steps, the quick
// questions and the roadmap's marks) in Node.
// Usage: node study.mjs <book folder>
// (any folder with study.js and practice/common.js: the built book, or
// site/static before a build)
import assert from "node:assert/strict";
import path from "node:path";
import { pathToFileURL } from "node:url";

const book = process.argv[2];
const study = await import(pathToFileURL(path.join(book, "study.js")));

// The path: a note is studied when read to the end, or when all its items
// were practised; the next note is the first one not studied.
const notes = [
  { id: "n1", items: ["a", "b"] },
  { id: "n2", items: ["c"] },
  { id: "n3", items: [] },
  { id: "n4", items: ["d"] },
];
let progress = study.courseProgress(notes, [{ item: "a" }, { item: "b" }, { item: "a" }, { item: "c" }]);
assert.deepEqual(
  progress.nodes.map((node) => [node.id, node.seen, node.total, node.studied]),
  [["n1", 2, 2, true], ["n2", 1, 1, true], ["n3", 0, 0, false], ["n4", 0, 1, false]],
);
assert.equal(progress.next, "n3", "a note without items is studied only once read");
assert.deepEqual([progress.studied, progress.seen, progress.total], [2, 3, 4]);
progress = study.courseProgress(notes, [{ item: "a" }], { n3: "2026-12-14", n2: "2026-12-13" });
assert.equal(progress.nodes[0].studied, false, "half the items practised is not studied");
assert.equal(progress.next, "n1");
assert.equal(study.courseProgress(notes, [{ item: "a" }, { item: "b" }, { item: "c" }, { item: "d" }], { n3: "x" }).next, null, "all studied");

assert.equal(study.readingMinutes(0), 1);
assert.equal(study.readingMinutes(180), 1);
assert.equal(study.readingMinutes(181), 2);
assert.equal(study.localDay(new Date(2026, 11, 4, 23, 59)), "2026-12-04");

// A note's steps, as kb builds the page: title and draft notice on top; the
// cue column; one step per ### part of the notes section (the ## goes with
// the first, a #### stays inside its part); the summary; the rule and
// sources stay at the bottom.
const page = [
  ["H1", "Dependency-driven builds (draft)"],
  ["BLOCKQUOTE", "Draft, not reviewed."],
  ["H2", "Cue Column"],
  ["UL", "…"],
  ["H2", "Notes Section"],
  ["H3", "1. Essence"],
  ["P", "…"],
  ["H3", "2. In the Reference Package"],
  ["P", "…"],
  ["H4", "Where the lists live"],
  ["P", "…"],
  ["H3", "3. Worked Example"],
  ["P", "…"],
  ["H3", "4. Elsewhere"],
  ["P", "…"],
  ["H2", "Summary Section"],
  ["P", "…"],
  ["HR", ""],
  ["P", "Sources: …", ["kb-sources"]],
].map(([tag, text, cls = []]) => ({ tag, text, cls }));
const plan = study.planSteps(page);
assert.deepEqual(plan.head, [0, 1], "the title and the draft notice stay on top");
assert.deepEqual(plan.tail, [17, 18]);
assert.deepEqual(
  plan.steps.map((step) => [step.blocks, step.title, step.kind, step.crumb]),
  [
    [[2, 3], "Cue Column", "cue", false],
    [[4, 5, 6], "1. Essence", "content", false],
    [[7, 8, 9, 10], "2. In the Reference Package", "content", true],
    [[11, 12], "3. Worked Example", "content", true],
    [[13, 14], "4. Elsewhere", "content", true],
    [[15, 16], "Summary Section", "summary", false],
  ],
);
assert.equal(plan.steps[1].section, "Notes Section", "a later ### step shows its ## above it");
// The kinds are found by the heading's start, case ignored (mdBook may add
// an anchor's text after it).
assert.equal(study.planSteps([{ tag: "H2", text: " CUE COLUMN ", cls: [] }, { tag: "H2", text: "summary section", cls: [] }]).steps.map((step) => step.kind).join(), "cue,summary");
assert.equal(study.planSteps([{ tag: "H1", text: "x", cls: [] }, { tag: "P", text: "y", cls: [] }]), null, "a page without sections has no steps");

// A quick question goes where its answer is: on the step that says it, and
// nowhere when no step does.
const steps = [
  { kind: "cue", text: "What decides whether a target is rebuilt? Why does a generated dependency file save time?" },
  { kind: "content", text: "A target is rebuilt when one of its prerequisites is newer than the target. Make compares modification times of the target and its prerequisites." },
  { kind: "content", text: "A generated dependency file lists every header a source includes, so make rebuilds exactly the objects whose inputs changed." },
  { kind: "content", text: "Ninja reads the same kind of dependency files and is faster to start." },
];
const when = {
  id: "a",
  type: "mcq",
  prompt: "When does make rebuild a target?",
  options: ["Whenever make is run again", "When a prerequisite is newer than the target"],
  answer: 1,
  explanation: "Make compares modification times of the target and its prerequisites.",
};
const why = {
  id: "b",
  type: "written",
  prompt: "Why does a generated dependency file save build time?",
  model_answer: "It lists every header a source includes, so make rebuilds exactly the objects whose inputs changed.",
};
const other = { id: "c", type: "mcq", prompt: "Which tool starts faster than make?", options: ["Ninja", "Bash"], answer: 0 };
assert.deepEqual([...study.matchChecks(steps, [when, other, why])].map(([step, item]) => [step, item.id]).sort(), [[1, "a"], [2, "b"]]);
assert.ok(study.fit(other, steps[3].text) < study.MIN_FIT, "a shared word of the topic is not a fit");
assert.equal(study.fit(why, steps[0].text) > 0, true);
assert.equal(study.matchChecks(steps, [why, { ...why, id: "d" }]).size, 1, "one question a step");
// An item fits where its answer is, not on a step that only shares some words.
const near = [{ kind: "content", text: steps[2].text }, { kind: "content", text: "A generated dependency file lists headers." }];
assert.deepEqual([...study.matchChecks(near, [why])].map(([step]) => step), [0]);
assert.equal(study.matchChecks(near.slice(1).concat(near[0]), [why, { ...why, id: "e" }]).size, 1, "a weak step is left without a question");
// A card fits by its back.
const card = { id: "f", type: "card", prompt: "What replaces hand-written makefiles?", back: "Generated file groups and option files." };
const parts = [steps[1], { kind: "content", text: "The build framework keeps generated file groups and option files instead of hand-written makefiles." }];
assert.deepEqual([...study.matchChecks(parts, [card])].map(([step]) => step), [1]);

// A quick card: its prompt, a button, then its back (safe Markdown), hidden
// until the button is pressed.
const quick = study.checkHtml({ ...card, back: "**Generated** file groups <script>x</script>" });
assert.match(quick, /QUICK CHECK/);
assert.match(quick, /<button type="button" class="kb-reveal">Show answer<\/button><div class="kb-ans" hidden><p><strong>Generated<\/strong> file groups &lt;script&gt;/);
assert.ok(!quick.includes("<script>"), "HTML in a card's back is escaped");
assert.match(study.checkHtml(why), /Done thinking: show the answer.*MODEL ANSWER/s);
assert.match(study.checkHtml(when), /class="kb-opt" data-option="\d"><b>A<\/b>/);
assert.match(study.checkHtml({ id: "g", type: "numeric", prompt: "How many seconds?", answer: 10, answer_unit: "s" }), /<b>Answer:<\/b> 10 s/);

// The roadmap: a topic is started when a note of it was read here or an
// item of it practised; questions.json tells whose a note or item is, and
// without it the ids' prefixes do (the longest topic id that fits).
const topics = ["make-cmake", "cmake", "make", "atlas-system-services"];
const data = {
  notes: { "make-cmake-n-01-dependency-driven-builds": { unit: "make-cmake" } },
  items: [{ id: "atlas-system-services-q-0001", unit: "atlas-system-services" }, { id: "glossary-os", unit: "glossary" }],
};
assert.deepEqual([...study.startedTopics(topics, {}, [], data)], []);
assert.deepEqual([...study.startedTopics(topics, { "make-cmake-n-01-dependency-driven-builds": "2026-12-14" }, [], data)], ["make-cmake"]);
assert.deepEqual([...study.startedTopics(topics, {}, [{ item: "atlas-system-services-q-0001" }, { item: "glossary-os" }], data)], ["atlas-system-services"], "the glossary is no chip");
assert.deepEqual([...study.startedTopics(topics, { "make-cmake-n-02-x": "d" }, [{ item: "cmake-q-0001" }])].sort(), ["cmake", "make-cmake"], "offline: by prefix");
assert.deepEqual([...study.startedTopics(topics, {}, [{ item: "make-q-7" }])], ["make"]);

console.log("study.js: all checks passed");
