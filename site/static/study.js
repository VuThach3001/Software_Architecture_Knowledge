// The topic, note and roadmap pages on this device, from its practice
// records (practice/, IndexedDB) and what it saved here (localStorage):
// - A topic page shows its notes as a path: what is studied, what is due
//   for review, and the next note to study.
// - A note is read one step at a time: the cue column first, then each part
//   of the notes section, with a quick question from the note's own practice
//   items after it, and the summary last. "Whole page" shows the page as
//   built instead; the choice is kept on this device.
// - The roadmap marks the topics started on this device.
// Nothing here is sent anywhere: the quick questions do not count as
// practice (the Today page schedules those).
import { all, edge, escape, keyPhrases, markdown, markdownLine, phrasePattern, shuffled } from "./practice/common.js";

const READ_KEY = "kb-read"; // { note id: "YYYY-MM-DD" }, notes read to the end on this device
const MODE_KEY = "kb-note-mode"; // "steps" or "page"
const STEP_KEY = "kb-step:"; // + note id, the step open in this tab
const WORDS_A_MINUTE = 180; // as kb build counts a note's reading time
const PRACTICE = new URL("practice/", import.meta.url);

// ---------------------------------------------------------------- small helpers

const saved = {
  get(key, fallback, storage = globalThis.localStorage) {
    try {
      const value = storage?.getItem(key);
      return value === null || value === undefined ? fallback : JSON.parse(value);
    } catch {
      return fallback;
    }
  },
  set(key, value, storage = globalThis.localStorage) {
    try {
      storage?.setItem(key, JSON.stringify(value));
    } catch {
      // private mode or full: the page still works, it just forgets
    }
  },
};

export function localDay(date = new Date()) {
  const pad = (number) => String(number).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

const daysBetween = (from, to) => Math.round((Date.parse(to) - Date.parse(from)) / 86400000);

/// Minutes to read some words, at least one.
export function readingMinutes(words) {
  return Math.max(1, Math.ceil(words / WORDS_A_MINUTE));
}

const wordsIn = (nodes) => nodes.reduce((sum, node) => sum + (node.textContent.match(/\S+/g) || []).length, 0);

async function questions() {
  const response = await fetch(new URL("questions.json", PRACTICE));
  if (!response.ok) throw new Error(`questions.json: ${response.status}`);
  return response.json();
}

// ---------------------------------------------------------------- the topic's path

/// Where each note of a path stands. `notes` in path order, each { id,
/// items } (its practice items' ids); `events` the review events on this
/// device; `read` the notes read to the end. A note is studied when it was
/// read to the end or all its items were practised; the next note is the
/// first one not studied.
export function courseProgress(notes, events, read = {}) {
  const practised = new Set(events.map((event) => event.item));
  const nodes = notes.map((note) => {
    const seen = note.items.filter((id) => practised.has(id)).length;
    const studied = Boolean(read[note.id]) || (note.items.length > 0 && seen === note.items.length);
    return { id: note.id, total: note.items.length, seen, studied };
  });
  return {
    nodes,
    next: nodes.find((node) => !node.studied)?.id ?? null,
    studied: nodes.filter((node) => node.studied).length,
    seen: nodes.reduce((sum, node) => sum + node.seen, 0),
    total: nodes.reduce((sum, node) => sum + node.total, 0),
  };
}

/// Reviews due today per note, from the same scheduler as the Today page,
/// asked for every due review (no time limit, no new items).
async function dueByNote(items, unit, events, exam) {
  const { loadScheduler } = await import(new URL("sched.js", PRACTICE).href);
  const scheduler = await loadScheduler(new URL("kb_sched.wasm", PRACTICE));
  const ids = new Set(items.map((item) => item.id));
  const plan = scheduler.plan({
    today: localDay(),
    items: items.map(({ id, unit, note, type }) => ({ id, unit, note, type })),
    units: [{ code: unit, weight: 1, ...(exam ? { exam } : {}) }],
    events: events.filter((event) => ids.has(event.item)).map(({ item, at, rating }) => ({ item, at, rating })),
    config: { minutes: 1e6, max_new: 0, written_per_day: 1e6 },
  });
  if (plan.error) throw new Error(plan.error);
  const due = new Map();
  for (const item of plan.items) if (item.reason === "review") due.set(item.note, (due.get(item.note) || 0) + 1);
  return due;
}

function bar(fraction) {
  return `<span class="kb-bar"><i style="width:${Math.round(Math.max(0, Math.min(1, fraction)) * 100)}%"></i></span>`;
}

async function showCourse(box, path) {
  const unit = box.dataset.unit;
  const nodes = [...path.querySelectorAll(".kb-node")];
  let data = { items: [] };
  let events = [];
  let settings = {};
  let flags = new Set();
  try {
    data = await questions();
  } catch {
    // offline before the first visit: the path stays as built
  }
  try {
    events = await all("events");
    settings = (await all("settings")).find((row) => row.id === "settings")?.value || {};
    flags = new Set((await all("flags")).map((flag) => flag.item));
  } catch {
    // no IndexedDB (private mode): nothing practised here
  }
  // Flagged items are left out, as on the Today page.
  const items = data.items.filter((item) => item.unit === unit && !flags.has(item.id));
  // A weight of 0 (Practice → Settings) pauses the topic: nothing of it is due.
  const paused = (settings.units?.[unit]?.weight ?? data.units?.find((entry) => entry.code === unit)?.weight ?? 1) <= 0;
  const notes = nodes.map((node) => ({ id: node.dataset.note, items: items.filter((item) => item.note === node.dataset.note).map((item) => item.id) }));
  const progress = courseProgress(notes, events, saved.get(READ_KEY, {}));
  // A target date set on this device (Practice → Settings), as the
  // scheduler's exam: reviews are fitted before it.
  const exam = settings.units?.[unit]?.exam;
  const away = exam && exam >= localDay() ? daysBetween(localDay(), exam) : null;

  box.innerHTML = `
    ${away !== null ? `<div class="kb-exam"><span>TARGET · ${escape(exam)}</span><b>${away ? `${away} day${away === 1 ? "" : "s"} left` : "TODAY"}</b></div>` : ""}
    <div class="kb-stats">
      <div><b>${progress.studied}</b><small>/${nodes.length}</small><span>notes studied</span>${bar(nodes.length ? progress.studied / nodes.length : 0)}</div>
      <div><b class="kb-due-count">…</b><span>reviews due</span></div>
      <div><b>${progress.seen}</b><small>/${progress.total}</small><span>items seen</span></div>
    </div>
    <a class="kb-go" href="${new URL("index.html", PRACTICE).href}">TODAY'S PRACTICE</a>
    ${paused ? `<p class="kb-hint">This topic is paused (weight 0 in Practice → Settings): nothing of it is due.</p>` : ""}`;

  progress.nodes.forEach((state, index) => {
    const node = nodes[index];
    const body = node.querySelector(".kb-body");
    node.classList.toggle("kb-done", state.studied);
    node.classList.toggle("kb-part", !state.studied && state.seen > 0);
    if (state.studied) {
      const number = node.querySelector(".kb-num");
      number.setAttribute("aria-label", `${number.textContent}, studied`);
      number.textContent = "✓";
    }
    if (state.total) body.insertAdjacentHTML("beforeend", bar(state.seen / state.total));
    if (state.id === progress.next) {
      node.classList.add("kb-next");
      body.insertAdjacentHTML("afterbegin", `<span class="kb-next-label">▶ NEXT</span>`);
      body.insertAdjacentHTML("beforeend", `<span class="kb-start">STUDY THIS NOTE →</span>`);
    }
  });

  try {
    const due = paused ? new Map() : await dueByNote(items, unit, events, exam);
    box.querySelector(".kb-due-count").textContent = [...due.values()].reduce((sum, count) => sum + count, 0);
    for (const node of nodes) {
      const count = due.get(node.dataset.note);
      if (count) node.querySelector(".kb-meta").insertAdjacentHTML("beforeend", `<span class="kb-due">${count} due</span>`);
    }
  } catch {
    box.querySelector(".kb-due-count").textContent = "–";
  }
}

// ---------------------------------------------------------------- a note, step by step

/// Cuts a note's page into steps. `blocks` are the page's top elements as
/// { tag, text, cls }: what comes before the first level-2 heading stays on
/// top (title, draft notice); the rule and sources at the end stay at the
/// bottom. Each level-2 section is a step, or one step per level-3 heading
/// when it has them (what comes before the first one goes with it): the
/// Notes Section gives one step per part (1. Essence, 2. In the Reference
/// Package …). Returns indexes into `blocks`.
export function planSteps(blocks) {
  const first = blocks.findIndex((block) => block.tag === "H2");
  if (first < 0) return null;
  let end = blocks.findIndex((block) => block.cls?.includes("kb-sources"));
  if (end < 0) end = blocks.length;
  if (end > first && blocks[end - 1].tag === "HR") end--;
  const kind = (text) => {
    const name = text.trim().toLowerCase();
    if (name.startsWith("cue column")) return "cue";
    if (name.startsWith("summary section")) return "summary";
    return "content";
  };
  const steps = [];
  let index = first;
  while (index < end) {
    let next = index + 1;
    while (next < end && blocks[next].tag !== "H2") next++;
    const section = blocks[index].text;
    const parts = [];
    for (let at = index + 1; at < next; at++) if (blocks[at].tag === "H3") parts.push(at);
    if (!parts.length) {
      steps.push({ blocks: range(index, next), title: section, section, kind: kind(section), crumb: false });
    } else {
      parts.forEach((start, part) => {
        const stop = parts[part + 1] ?? next;
        steps.push({ blocks: range(part ? start : index, stop), title: blocks[start].text, section, kind: kind(section), crumb: part > 0 });
      });
    }
    index = next;
  }
  return { head: range(0, first), steps, tail: range(end, blocks.length) };
}

const range = (from, to) => Array.from({ length: Math.max(0, to - from) }, (_, offset) => from + offset);

/// How well a practice item fits a step's text: the item's key phrases
/// (keyPhrases: its answer's, worth twice, and its question's) found in the
/// text, each worth its number of words.
export function fit(item, text) {
  const weights = new Map();
  for (const phrase of keyPhrases(item, true)) weights.set(phrase, 1);
  for (const phrase of keyPhrases(item)) weights.set(phrase, 2);
  const words = text.normalize("NFC").toLowerCase();
  let score = 0;
  for (const [phrase, weight] of weights) if (edge(phrasePattern([phrase])).test(words)) score += weight * phrase.split(" ").length;
  return score;
}

/// The least fit for a quick question: what the step says must answer it,
/// not one shared word of the topic.
export const MIN_FIT = 12;
/// A step must fit an item at least this share as well as the item's best
/// step does: an item is asked where its answer is, or nowhere.
export const NEAR_BEST = 0.4;

/// Which content step gets which practice item: the best fits first, one
/// item per step and each item once, and only where it fits (MIN_FIT and
/// NEAR_BEST), so a quick question asks about what was just read. `steps`
/// are { kind, text }.
export function matchChecks(steps, items, min = MIN_FIT) {
  const pairs = [];
  items.forEach((item, order) => {
    const scores = steps.map((step) => (step.kind === "content" ? fit(item, step.text) : 0));
    const best = Math.max(0, ...scores);
    scores.forEach((score, index) => {
      if (score >= min && score >= best * NEAR_BEST) pairs.push({ index, item, order, score });
    });
  });
  // Ties go to the earlier item, then the earlier step.
  pairs.sort((a, b) => b.score - a.score || a.order - b.order || a.index - b.index);
  const checks = new Map();
  const used = new Set();
  for (const pair of pairs) {
    if (checks.has(pair.index) || used.has(pair.item)) continue;
    checks.set(pair.index, pair.item);
    used.add(pair.item);
  }
  return checks;
}

let katexLoading;
function loadKatex() {
  if (globalThis.katex) return Promise.resolve();
  katexLoading ||= new Promise((resolve) => {
    const script = document.createElement("script");
    script.src = new URL("katex/katex.min.js", import.meta.url).href;
    script.onload = resolve;
    script.onerror = resolve; // math then shows as written
    document.head.append(script);
  });
  return katexLoading;
}

const LETTERS = "ABCDEF";

/// A quick question's HTML: an MCQ's options to pick from; any other item
/// (a card, a numeric or written one) to think over, then a button shows
/// its answer (a card's back, the model answer …).
export function checkHtml(item) {
  const head = `<div class="kb-check-head">? QUICK CHECK</div><div class="kb-q">${markdown(item.prompt)}</div>`;
  const foot = `<p class="kb-check-foot">This item is also on the Today page; answering here does not count toward its schedule.</p>`;
  if (item.type === "mcq" && Array.isArray(item.options)) {
    const order = shuffled(item.options.length, item.id);
    const options = order
      .map((option, place) => `<button type="button" class="kb-opt" data-option="${option}"><b>${LETTERS[place]}</b><span>${markdownLine(item.options[option])}</span></button>`)
      .join("");
    return `${head}<div class="kb-opts">${options}</div><div class="kb-fb" aria-live="polite"></div>${foot}`;
  }
  let answer = "";
  if (item.type === "card" && item.back) answer = markdown(item.back);
  if (item.type === "numeric") answer = `<p><b>Answer:</b> ${escape(item.answer)} ${escape(item.answer_unit || "")}</p>`;
  if (item.model_answer) answer += `<div class="kb-ans-head">MODEL ANSWER</div>${markdown(item.model_answer)}`;
  // The rubric is a hint for marking oneself, not part of the answer.
  if (Array.isArray(item.rubric) && item.rubric.length)
    answer +=
      `<div class="kb-tip"><div class="kb-tip-head">MARKING GUIDE</div><p class="kb-tip-lead">A full answer has these points; tick off the ones you wrote.</p>` +
      `<ul>${item.rubric.map((point) => `<li>${markdownLine(point)}</li>`).join("")}</ul></div>`;
  if (item.explanation) answer += markdown(item.explanation);
  if (!answer) answer = `<p>Answer it on the Today page.</p>`;
  const button = item.type === "card" ? "Show answer" : "Done thinking: show the answer";
  return `${head}<button type="button" class="kb-reveal">${button}</button><div class="kb-ans" hidden>${answer}</div>${foot}`;
}

function bindCheck(box, item) {
  for (const button of box.querySelectorAll(".kb-opt")) {
    button.addEventListener("click", () => {
      const right = Number(button.dataset.option) === Number(item.answer);
      let letter = "";
      for (const other of box.querySelectorAll(".kb-opt")) {
        other.disabled = true;
        if (Number(other.dataset.option) === Number(item.answer)) {
          other.classList.add("kb-ok");
          letter = other.querySelector("b").textContent;
        }
      }
      if (!right) button.classList.add("kb-bad");
      box.querySelector(".kb-fb").innerHTML =
        `<p class="${right ? "kb-ok-text" : "kb-bad-text"}">${right ? "✓ Right" : `✗ Not quite: the answer is ${letter}`}</p>${item.explanation ? markdown(item.explanation) : ""}`;
    });
  }
  box.querySelector(".kb-reveal")?.addEventListener("click", (event) => {
    event.currentTarget.remove();
    box.querySelector(".kb-ans").hidden = false;
  });
}

/// The cue questions as a to-do list: each one a button that ticks
/// [x] when it was answered from memory, counted below the list. Kept for
/// this tab only: it is a check before reading, not a record. `changed`
/// gets the ticked questions' places after each tick.
function todo(section, id, changed = () => {}) {
  const list = section.querySelector("ul, ol");
  if (!list) return;
  list.classList.add("kb-todo");
  const key = `kb-cue:${id}`;
  const ticked = new Set(saved.get(key, [], globalThis.sessionStorage));
  const entries = [...list.children];
  const count = document.createElement("p");
  count.className = "kb-todo-count";
  const update = () => {
    count.textContent = `[${ticked.size}/${entries.length}] answered from memory`;
  };
  entries.forEach((entry, index) => {
    const button = document.createElement("button");
    button.type = "button";
    button.setAttribute("aria-pressed", String(ticked.has(index)));
    // The question in one box beside its [ ] mark: math, bold and links
    // stay in the line instead of each becoming a column of the button.
    const text = document.createElement("span");
    text.className = "kb-todo-text";
    text.append(...entry.childNodes);
    button.append(text);
    entry.append(button);
    button.addEventListener("click", () => {
      if (ticked.has(index)) ticked.delete(index);
      else ticked.add(index);
      button.setAttribute("aria-pressed", String(ticked.has(index)));
      saved.set(key, [...ticked], globalThis.sessionStorage);
      update();
      changed(ticked);
    });
  });
  list.after(count);
  update();
  changed(ticked);
}

/// The cue questions again, beside the note on a wide screen (kb.css
/// shows it from 1280px, or 1400px with the menu open): read with the
/// questions in view. `list` is a copy of the cue step's list, made before
/// todo() turns it into buttons.
function cueAside(list) {
  const aside = document.createElement("aside");
  aside.className = "kb-cues";
  aside.setAttribute("aria-label", "Cue questions");
  list.className = "kb-cue-list";
  list.removeAttribute("id");
  for (const element of list.querySelectorAll("[id]")) element.removeAttribute("id");
  // Each question in one box beside its [ ] mark, nested lists below it.
  for (const entry of list.children) {
    const text = document.createElement("div");
    text.className = "kb-cue-text";
    text.append(...entry.childNodes);
    entry.append(text);
  }
  // The box sticks inside the column, which spans the whole note (kb.css).
  const box = document.createElement("div");
  box.className = "kb-cues-box";
  box.innerHTML = `<div class="kb-cues-head">? CUE QUESTIONS</div>`;
  box.append(list);
  box.insertAdjacentHTML("beforeend", `<p class="kb-hint">As you read, answer each question again where the note answers it.</p>`);
  aside.append(box);
  return aside;
}

function showNote(main, sources) {
  const id = sources.dataset.note;
  const blocks = [...main.children];
  const plan = planSteps(blocks.map((element) => ({ tag: element.tagName, text: element.textContent, cls: [...element.classList] })));
  // Only a note (it opens with its cue column) is read in steps: a generated
  // page with sources (the glossary, say) stays whole.
  if (!plan || plan.steps.length < 2 || plan.steps[0].kind !== "cue") return;

  // The steps, built from the page's own elements (moved, not copied).
  const holder = document.createElement("div");
  holder.className = "kb-steps";
  let aside = null;
  const steps = plan.steps.map((step) => {
    const section = document.createElement("section");
    section.className = `kb-step kb-${step.kind}`;
    if (step.crumb) section.insertAdjacentHTML("beforeend", `<div class="kb-crumb">## ${escape(step.section)} ›</div>`);
    for (const index of step.blocks) section.append(blocks[index]);
    if (step.kind === "cue") {
      section.querySelector("h2")?.insertAdjacentHTML("afterend", `<p class="kb-hint">Answer each question yourself, tick [x] the ones you remembered, then read on.</p>`);
      // The column copies the first cue list; only that list's ticks
      // show there (a cue section cut by ### headings has more).
      const list = section.querySelector("ul, ol");
      if (!aside && list) {
        aside = cueAside(list.cloneNode(true));
        const entries = [...aside.querySelector(".kb-cue-list").children];
        todo(section, id, (ticked) => entries.forEach((entry, index) => entry.classList.toggle("kb-ticked", ticked.has(index))));
      } else {
        todo(section, id);
      }
    }
    holder.append(section);
    return section;
  });
  const after = blocks[plan.tail[0]] || null;
  main.insertBefore(holder, after);

  const top = document.createElement("div");
  top.className = "kb-stepbar";
  top.innerHTML = `<div class="kb-stepline"><span class="kb-count"></span><span class="kb-left"></span>
    <button type="button" class="kb-mode"></button></div>
    <div class="kb-segs">${steps.map(() => "<i></i>").join("")}</div>`;
  main.insertBefore(top, holder);

  const nav = document.createElement("div");
  nav.className = "kb-stepnav";
  nav.innerHTML = `<button type="button" class="kb-prev">← Back</button><button type="button" class="kb-next-step">Next →</button>`;
  main.insertBefore(nav, after);

  if (aside) {
    // A second column beside all of the page's blocks (kb.css, wide screens).
    main.append(aside);
    main.classList.add("kb-with-cues");
    aside.style.gridRow = `1 / span ${main.children.length - 1}`;
  }

  const words = steps.map((step) => wordsIn([step]));
  const read = () => Boolean(saved.get(READ_KEY, {})[id]);
  // A search result opens the whole page, where its words are marked.
  const searching = new URLSearchParams(location.search).has("highlight");
  let stepping = saved.get(MODE_KEY, "steps") !== "page" && !searching;
  let current = Math.min(Number(saved.get(STEP_KEY + id, 0, globalThis.sessionStorage)) || 0, steps.length - 1);
  let finished = false;
  // The note's flashcards on the Today page, once its items are known.
  let deck = null;

  const render = () => {
    main.classList.toggle("kb-stepping", stepping);
    // On the cue step itself, the questions beside it would be twice there.
    main.classList.toggle("kb-on-cue", plan.steps[current].kind === "cue");
    steps.forEach((step, index) => step.classList.toggle("kb-cur", index === current));
    top.querySelectorAll(".kb-segs i").forEach((segment, index) => {
      segment.className = index < current ? "kb-seg-done" : index === current ? "kb-seg-cur" : "";
    });
    top.querySelector(".kb-count").textContent = stepping ? `STEP ${current + 1}/${steps.length}` : `${steps.length} STEPS`;
    const left = stepping ? words.slice(current).reduce((sum, count) => sum + count, 0) : words.reduce((sum, count) => sum + count, 0);
    top.querySelector(".kb-left").textContent = `~${readingMinutes(left)}′ ${stepping ? "left" : "read"}`;
    top.querySelector(".kb-mode").textContent = stepping ? "≡ whole page" : "▤ step by step";
    const last = current === steps.length - 1;
    const prev = nav.querySelector(".kb-prev");
    const next = nav.querySelector(".kb-next-step");
    prev.hidden = !stepping;
    prev.disabled = current === 0;
    if (finished || (!stepping && read())) {
      next.textContent = "✓ Studied";
      next.disabled = true;
    } else {
      next.disabled = false;
      next.textContent = !stepping ? "✓ Mark as studied" : last ? "✓ Finish the note" : "Next →";
    }
    nav.classList.toggle("kb-finished", finished);
    saved.set(STEP_KEY + id, current, globalThis.sessionStorage);
  };

  const go = (index, scroll = true) => {
    current = Math.max(0, Math.min(steps.length - 1, index));
    finished = false;
    nav.querySelector(".kb-done-links")?.remove();
    render();
    if (scroll) top.scrollIntoView({ block: "start" });
  };

  const finish = () => {
    saved.set(READ_KEY, { ...saved.get(READ_KEY, {}), [id]: localDay() });
    finished = true;
    render();
    nav.querySelector(".kb-done-links")?.remove();
    const following = document.querySelector("a.nav-chapters.next, a.mobile-nav-chapters.next");
    nav.insertAdjacentHTML(
      "beforeend",
      `<div class="kb-done-links"><a href="index.html">← Topic path</a>${deck ? `<a href="${escape(deck)}">⟲ Flip this note's cards</a>` : ""}${
        following ? `<a class="kb-go-next" href="${escape(following.getAttribute("href"))}">Next page →</a>` : ""
      }</div>`,
    );
  };

  nav.querySelector(".kb-prev").addEventListener("click", () => go(current - 1));
  nav.querySelector(".kb-next-step").addEventListener("click", () => {
    if (stepping && current < steps.length - 1) go(current + 1);
    else finish();
  });
  top.querySelector(".kb-mode").addEventListener("click", () => {
    stepping = !stepping;
    saved.set(MODE_KEY, stepping ? "steps" : "page");
    render();
  });

  // An anchor (the outline in the menu, a link to a section) opens its step.
  const toAnchor = () => {
    const target = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
    const index = target ? steps.findIndex((step) => step.contains(target)) : -1;
    if (index < 0) return;
    if (stepping && index !== current) go(index, false);
    target.scrollIntoView();
  };
  addEventListener("hashchange", toAnchor);

  // ← and → move between steps; at the first or last step they go on to
  // the previous or next note, as mdBook does.
  document.addEventListener(
    "keydown",
    (event) => {
      if (!stepping || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      if (event.target.closest?.("input, textarea, select, [contenteditable]")) return;
      if (event.key === "ArrowRight" && current < steps.length - 1) go(current + 1);
      else if (event.key === "ArrowLeft" && current > 0) go(current - 1);
      else return;
      event.preventDefault();
      event.stopImmediatePropagation();
    },
    true,
  );

  render();
  if (location.hash) toAnchor();

  // The quick questions, once the items are in.
  questions()
    .then(async (data) => {
      // Flagged items ("Report a problem") are neither cards nor quick questions.
      const flags = new Set(await all("flags").then((rows) => rows.map((flag) => flag.item), () => []));
      const items = data.items.filter((item) => item.note === id && !flags.has(item.id));
      if (items.length) {
        deck = new URL(`index.html?note=${encodeURIComponent(id)}`, PRACTICE).href;
        top.querySelector(".kb-mode").insertAdjacentHTML("beforebegin", `<a class="kb-deck" href="${escape(deck)}">⟲ ${items.length} card${items.length === 1 ? "" : "s"}</a>`);
      }
      const checks = matchChecks(
        plan.steps.map((step, index) => ({ kind: step.kind, text: steps[index].textContent })),
        items,
      );
      if ([...checks.values()].some((item) => JSON.stringify(item).includes("$"))) await loadKatex();
      for (const [index, item] of checks) {
        const box = document.createElement("div");
        box.className = "kb-check";
        box.innerHTML = checkHtml(item);
        bindCheck(box, item);
        steps[index].append(box);
      }
    })
    .catch(() => {});
}

// ---------------------------------------------------------------- the roadmap

/// The topics started on this device, of `topics` (ids): a note of theirs
/// read to the end (`read`, note id → day) or an item of theirs practised
/// (`events`). `data` (questions.json) gives each note's and item's topic;
/// without it (offline before the first visit) an id is read by its
/// prefix, as kb names them: `<topic id>-n-…` for a note, `<topic id>-q-…`
/// for an item, the longest topic id that fits.
export function startedTopics(topics, read = {}, events = [], data = null) {
  const longest = [...topics].sort((a, b) => b.length - a.length);
  const byPrefix = (id, mark) => longest.find((topic) => id.startsWith(`${topic}${mark}`));
  const units = new Map((data?.items || []).map((item) => [item.id, item.unit]));
  const started = new Set();
  for (const note of Object.keys(read || {})) started.add(data?.notes?.[note]?.unit ?? byPrefix(note, "-n-"));
  for (const event of events) started.add(units.get(event.item) ?? byPrefix(event.item, "-q-"));
  return new Set(topics.filter((topic) => started.has(topic)));
}

async function showRoadmap(roadmap) {
  const chips = [...roadmap.querySelectorAll(".kb-chip[data-topic]")];
  if (!chips.length) return;
  let data = null;
  let events = [];
  try {
    data = await questions();
  } catch {
    // offline before the first visit: ids are read by their prefix
  }
  try {
    events = await all("events");
  } catch {
    // no IndexedDB (private mode): nothing practised here
  }
  const started = startedTopics(chips.map((chip) => chip.dataset.topic), saved.get(READ_KEY, {}), events, data);
  for (const chip of chips) {
    if (!started.has(chip.dataset.topic)) continue;
    chip.classList.add("kb-started");
    chip.title = chip.title ? `${chip.title} · started on this device` : "Started on this device";
  }
}

// ---------------------------------------------------------------- start

function start() {
  // print.html holds every page: it stays as it is.
  const courses = document.querySelectorAll(".kb-course[data-unit]");
  const path = document.querySelector(".kb-path");
  if (courses.length === 1 && path) showCourse(courses[0], path);
  const roadmaps = document.querySelectorAll(".kb-roadmap");
  if (roadmaps.length === 1) showRoadmap(roadmaps[0]);
  const notes = document.querySelectorAll(".kb-sources[data-note]");
  const main = document.querySelector("main");
  if (notes.length === 1 && main && notes[0].parentElement === main) showNote(main, notes[0]);
}

if (typeof document !== "undefined") {
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
}
