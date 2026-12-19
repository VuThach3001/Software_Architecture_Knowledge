// The Today page: the day's practice from the reviewed items, planned by the
// same scheduler as `kb today` (kb-sched, built for WebAssembly). Progress is
// an append-only list of review events kept in IndexedDB on this device. With
// sync on, it is pushed to and pulled from the progress Worker (sync/), so
// every device has the same; it can also be exported to a file and imported.
import { loadScheduler } from "./sched.js";
import { all, edge, escape, keyPhrases, markdown, markdownLine, phrasePattern, put, shuffled } from "./common.js";

export { keyPhrases, markdown, shuffled };

const RATINGS = [
  { value: 1, label: "Again" },
  { value: 2, label: "Hard" },
  { value: 3, label: "Good" },
  { value: 4, label: "Easy" },
];
// style: "quiz" answers each item by its type; "flash" shows it as a card to
// recall, then turned over to rate. A card item is always shown as a card.
const DEFAULTS = { minutes: 35, max_new: 20, written_per_day: 1, units: {}, style: "quiz" };
const EPOCH = "1970-01-01T00:00:00.000Z";

const $ = (selector) => document.querySelector(selector);
const state = { data: null, scheduler: null, settings: null, queue: [], again: new Set(), done: 0 };

// ---------------------------------------------------------------- storage

async function loadSettings() {
  const rows = await all("settings");
  const row = rows.find((entry) => entry.id === "settings");
  const saved = row?.value || {};
  // Settings saved before sync existed have no time: the oldest of all, so
  // they are sent once and any device's later change wins.
  state.settingsChangedAt = row ? utc(row.changed_at) : "";
  state.settingsPushed = row ? Boolean(row.changed_at) && row.pushed !== false : true;
  state.sync = rows.find((entry) => entry.id === "sync")?.value || null;
  return { ...DEFAULTS, ...saved, units: { ...(saved.units || {}) } };
}

// A time as UTC, as the Worker compares them; none is the oldest of all.
function utc(time) {
  const date = new Date(time || EPOCH);
  return Number.isNaN(date.getTime()) ? EPOCH : date.toISOString();
}

// changed_at (UTC) orders the settings of different devices: the newest wins.
function saveSettings(changedAt = new Date().toISOString()) {
  state.settingsChangedAt = changedAt;
  // Today's plan is made again on the way back to the Today tab.
  state.replan = true;
  state.settingsPushed = false;
  scheduleSync();
  return put("settings", [{ id: "settings", value: state.settings, changed_at: changedAt, pushed: false }]);
}

// ---------------------------------------------------------------- time

// The device's local time with its offset, e.g. 2026-12-14T20:05:09+07:00:
// the scheduler reads the date part as the local day. With `ms`, the
// milliseconds too, so two ratings in one second are two events.
export function localTime(date = new Date(), ms = false) {
  const pad = (number) => String(Math.abs(number)).padStart(2, "0");
  const offset = -date.getTimezoneOffset();
  const sign = offset >= 0 ? "+" : "-";
  return (
    `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}` +
    `T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}` +
    (ms ? `.${String(date.getMilliseconds()).padStart(3, "0")}` : "") +
    `${sign}${pad(Math.trunc(offset / 60))}:${pad(offset % 60)}`
  );
}

const today = () => localTime().slice(0, 10);

// ---------------------------------------------------------------- text

// ---------------------------------------------------------------- checking

const number = (text) => Number(String(text).trim().replace(/\s/g, "").replace(",", "."));

// A numeric answer is right within the relative tolerance (2% unless the item
// says otherwise) or the absolute one, whichever is larger; the unit is
// checked apart, written as in the item (spaces ignored, case kept: mV ≠ MV).
export function checkNumeric(item, value, unit) {
  const given = number(value);
  const answer = Number(item.answer);
  const allowed = Math.max(Math.abs(answer) * (item.tolerance ?? 0.02), item.abs_tolerance ?? 0);
  const valueRight = Number.isFinite(given) && Math.abs(given - answer) <= allowed + 1e-12;
  const clean = (text) => String(text || "").replace(/\s/g, "");
  const unitRight = !item.answer_unit || clean(unit) === clean(item.answer_unit);
  return { valueRight, unitRight };
}

const days = (count) => (count <= 0 ? "today" : count === 1 ? "1 day" : count < 31 ? `${count} days` : count < 365 ? `${Math.round(count / 30)} mo` : `${(count / 365).toFixed(1)} yr`);

// ---------------------------------------------------------------- sync

// The stores that sync, by the kind of record the Worker keeps.
const KINDS = { events: "event", answers: "answer", errors: "error", flags: "flag" };
const STORE_OF = Object.fromEntries(Object.entries(KINDS).map(([store, kind]) => [kind, store]));
// The Worker's limits (sync/src/api.rs), kept under.
const PUSH_RECORDS = 500;
const PUSH_BYTES = 768 * 1024;
const RECORD_BYTES = 20 * 1024;

// A stored record as the Worker takes it: the id apart, the rest as the body.
export function toRecord(store, row) {
  const { id, pushed, ...body } = row;
  return { kind: KINDS[store], id, body };
}

// A pulled record as it is stored here, marked as already on the Worker.
export function fromRecord(record) {
  const store = STORE_OF[record.kind];
  if (!store || typeof record.id !== "string" || !record.body || typeof record.body !== "object") return null;
  return { store, row: { ...record.body, id: record.id, pushed: true } };
}

// What the Worker accepts (sync/src/api.rs). A record it would refuse, too
// large or from an odd imported file, stays on this device: one would make
// the whole push be refused, every time.
export function sendable(record) {
  const { kind, id, body } = record;
  const time = (value) => typeof value === "string" && value.length <= 40 && /^\d{4}-\d{2}-\d{2}[0-9A-Za-z:+.-]*$/.test(value);
  return (
    typeof id === "string" &&
    id.length >= 1 &&
    new TextEncoder().encode(id).length <= 200 &&
    !/[\u0000-\u001f\u007f-\u009f]/.test(id) &&
    wellFormed(id) &&
    wellFormed(body) &&
    typeof body.item === "string" &&
    /^[a-z0-9-]{1,100}$/.test(body.item) &&
    time(body.at) &&
    (kind !== "event" || [1, 2, 3, 4].includes(body.rating)) &&
    new TextEncoder().encode(JSON.stringify(body)).length <= RECORD_BYTES - 512
  );
}

// No lone surrogate in any text: JSON.stringify writes it as \udXXX, which
// the Worker's JSON parser refuses.
function wellFormed(value) {
  if (typeof value === "string") return !/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/.test(value);
  if (value && typeof value === "object") return Object.values(value).every(wellFormed);
  return true;
}

// Rows split into pushes the Worker takes: at most PUSH_RECORDS records and
// PUSH_BYTES of JSON each.
export function batches(records) {
  const out = [];
  let batch = [];
  let bytes = 0;
  for (const record of records) {
    const size = new TextEncoder().encode(JSON.stringify(record)).length + 1;
    if (batch.length && (batch.length >= PUSH_RECORDS || bytes + size > PUSH_BYTES)) {
      out.push(batch);
      batch = [];
      bytes = 0;
    }
    batch.push(record);
    bytes += size;
  }
  if (batch.length) out.push(batch);
  return out;
}

// Settings from another device: taken whole when newer than this device's.
export function newerSettings(record, changedAt) {
  const body = record.body || {};
  if (typeof body.changed_at !== "string" || !(utc(body.changed_at) > utc(changedAt))) return null;
  const { changed_at, ...value } = body;
  return { ...DEFAULTS, ...value, units: { ...(value.units || {}) } };
}

function syncStatus(text) {
  const status = $("#sync-status");
  if (status) status.textContent = text;
}

async function call(config, path, options = {}) {
  const { url, key } = config;
  const response = await fetch(url.replace(/\/+$/, "") + path, {
    ...options,
    headers: { Authorization: `Bearer ${key}`, ...(options.body ? { "Content-Type": "application/json" } : {}) },
    signal: AbortSignal.timeout(15000),
  });
  const answer = await response.json().catch(() => ({}));
  if (response.status === 401) throw new Error("wrong key");
  if (!response.ok) throw new Error(answer.error || `HTTP ${response.status}`);
  return answer;
}

let syncing = null;
let syncTimer = null;

// Soon after a change, so a few ratings go in one push.
function scheduleSync() {
  if (!state.sync) return;
  clearTimeout(syncTimer);
  syncTimer = setTimeout(() => sync().catch(() => {}), 5000);
}

// Push what this device has not pushed, then pull what came after the last
// record seen; a failed push does not stop the pull. Returns how many records
// were pulled. The settings of the sync are read once: when they change
// meanwhile (another address, sync off), this run's position is not kept.
export function sync() {
  if (!state.sync || (globalThis.navigator && navigator.onLine === false)) return Promise.resolve(0);
  syncing ||= (async () => {
    const config = state.sync;
    const current = () => state.sync === config;
    let sent = 0;
    let received = 0;
    const errors = [];
    try {
      for (const store of Object.keys(KINDS)) {
        const waiting = (await all(store)).filter((row) => row.pushed !== true);
        const refused = waiting.filter((row) => !sendable(toRecord(store, row)));
        const ready = waiting.filter((row) => sendable(toRecord(store, row)));
        for (const rows of batches(ready.map((row) => ({ row, record: toRecord(store, row) })))) {
          if (!current()) return 0;
          await call(config, "/records", { method: "POST", body: JSON.stringify({ records: rows.map((entry) => entry.record) }) });
          await put(store, rows.map((entry) => ({ ...entry.row, pushed: true })));
          sent += rows.length;
        }
        if (refused.length) await put(store, refused.map((row) => ({ ...row, pushed: true, local_only: true })));
      }
      if (!state.settingsPushed && state.settingsChangedAt && current()) {
        const changedAt = state.settingsChangedAt;
        const body = { ...state.settings, changed_at: changedAt };
        await call(config, "/records", { method: "POST", body: JSON.stringify({ records: [{ kind: "settings", id: "settings", body }] }) });
        if (state.settingsChangedAt === changedAt) {
          state.settingsPushed = true;
          await put("settings", [{ id: "settings", value: state.settings, changed_at: changedAt, pushed: true }]);
        }
      }
    } catch (error) {
      errors.push(`send: ${error.message}`);
    }
    try {
      for (let more = true; more && current(); ) {
        const page = await call(config, `/records?since=${Number(config.since) || 0}`);
        if (!current()) break;
        const byStore = {};
        for (const record of page.records) {
          if (record.kind === "settings") {
            const settings = newerSettings(record, state.settingsChangedAt);
            if (settings) {
              state.settings = settings;
              state.settingsChangedAt = record.body.changed_at;
              state.settingsPushed = true;
              await put("settings", [{ id: "settings", value: settings, changed_at: record.body.changed_at, pushed: true }]);
            }
            continue;
          }
          const local = fromRecord(record);
          if (local) (byStore[local.store] ||= []).push(local.row);
        }
        for (const [store, rows] of Object.entries(byStore)) await put(store, rows);
        received += page.records.length;
        config.since = page.next;
        config.last = localTime();
        await put("settings", [{ id: "sync", value: config }]);
        more = page.more;
      }
    } catch (error) {
      errors.push(`receive: ${error.message}`);
    } finally {
      syncing = null;
    }
    if (!current()) return received;
    if (errors.length) {
      syncStatus(`Not synced (${errors.join("; ")}). Progress is still saved on this device.`);
      throw new Error(errors.join("; "));
    }
    syncStatus(`Synced at ${config.last.slice(11, 16)}: sent ${sent}, received ${received}.`);
    return received;
  })();
  return syncing;
}

// ---------------------------------------------------------------- planning

/// The day's plan. With `note`, only that note's items, with no limit on
/// time or new items: every one of them due or new (a deck of its cards).
async function makePlan(note = null) {
  const { data, settings } = state;
  const flags = new Set((await all("flags")).map((flag) => flag.item));
  const weight = (unit) => settings.units[unit.code]?.weight ?? unit.weight ?? 1;
  const active = new Set(data.units.filter((unit) => note || weight(unit) > 0).map((unit) => unit.code));
  const items = data.items.filter((item) => active.has(item.unit) && !flags.has(item.id) && (!note || item.note === note));
  const planned = new Set(items.map((item) => item.id));
  const input = {
    today: today(),
    items: items.map(({ id, unit, note, type }) => ({ id, unit, note, type })),
    units: data.units
      .filter((unit) => active.has(unit.code))
      .map((unit) => ({ code: unit.code, weight: weight(unit), ...(settings.units[unit.code]?.exam ? { exam: settings.units[unit.code].exam } : {}) })),
    // Events of every item still practised (paused topics and flagged items left out).
    events: (await all("events")).filter((event) => planned.has(event.item)).map(({ item, at, rating }) => ({ item, at, rating })),
    config: note
      ? { minutes: 1e6, max_new: 1e6, written_per_day: 1e6 }
      : { minutes: Number(settings.minutes), max_new: Number(settings.max_new), written_per_day: Number(settings.written_per_day) },
  };
  return state.scheduler.plan(input);
}

/// The note's cards, from its page ("Flip this note's cards"): those due or new
/// first, as the scheduler orders them, then the rest of the note's items.
/// They are rated as any review, so the schedule learns from them.
async function startDeck(id) {
  const note = state.data.notes[id];
  const plan = await makePlan(id);
  const flags = new Set((await all("flags")).map((flag) => flag.item));
  const planned = new Set(plan.items.map((item) => item.id));
  const rest = state.data.items
    .filter((item) => item.note === id && !planned.has(item.id) && !flags.has(item.id))
    .map(({ id: item, unit, type }) => ({ id: item, unit, note: id, type, reason: "review", next: null }));
  state.deck = { id, title: note.title };
  state.plan = plan;
  state.queue = [...plan.items, ...rest];
  state.again = new Set();
  state.done = 0;
  $("#summary").innerHTML = `Cards · ${escape(note.title)} · ${state.queue.length} card${state.queue.length === 1 ? "" : "s"} · <a href="index.html">today's practice</a>`;
  $("#build").textContent = "";
  if (state.queue.length) showNext();
  else showDone();
}

async function startToday() {
  state.replan = false;
  const deck = new URLSearchParams(location.search).get("note");
  if (deck && state.data.notes[deck]) return startDeck(deck);
  state.deck = null;
  const plan = await makePlan();
  state.plan = plan;
  state.queue = plan.items.slice();
  state.again = new Set();
  state.done = 0;
  const parts = [];
  if (plan.due > plan.backlog) parts.push(`${plan.due - plan.backlog} to review`);
  if (plan.new) parts.push(`${plan.new} new`);
  let summary = parts.length ? `${parts.join(" · ")} · about ${Math.round(plan.minutes)} min` : "";
  if (plan.done) summary += `${summary ? " · " : ""}${plan.done} done today`;
  if (plan.backlog) summary += ` · ${plan.backlog} reviews held over to later days`;
  $("#summary").textContent = summary;
  $("#build").textContent = plan.notes.length ? `Scheduler notes: ${plan.notes.join("; ")}` : "";
  if (plan.items.length) showHome(plan);
  else showDone();
}

// ---------------------------------------------------------------- start screen

const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// A bar of block characters, as a terminal draws one: the filled share of
/// `width` cells, and the rest shaded.
export function bar(fraction, width = 20) {
  const on = Math.round(Math.max(0, Math.min(1, fraction || 0)) * width);
  return `<span class="on">${"█".repeat(on)}</span><span class="off">${"░".repeat(width - on)}</span>`;
}

/// Whole days from one ISO date (YYYY-MM-DD) to another.
export function daysBetween(from, to) {
  return Math.round((Date.parse(to) - Date.parse(from)) / 86400000);
}

/// The nearest target date today or later, from the settings (the
/// scheduler's exam: no review is put after it).
function nextExam() {
  const exams = Object.entries(state.settings.units)
    .filter(([, own]) => own.exam && own.exam >= today())
    .map(([code, own]) => ({ code, date: own.exam, name: state.data.units.find((unit) => unit.code === code)?.name || "" }))
    .sort((a, b) => a.date.localeCompare(b.date));
  return exams[0];
}

/// Rows of block bars, one per label, scaled to the largest count.
function rows(entries, width = 12) {
  const peak = Math.max(1, ...entries.map((entry) => entry.count));
  return entries
    .map(
      (entry) => `<div class="row${entry.mark ? " mark" : ""}"><span class="label" title="${escape(entry.label)}">${escape(entry.label)}</span>` +
        `<span class="fill">${"█".repeat(Math.round((entry.count / peak) * width)) || "·"}</span><span class="n">${String(entry.count).padStart(2, "0")}</span></div>`,
    )
    .join("");
}

function forecast(plan) {
  const now = new Date(`${today()}T12:00:00`);
  return plan.forecast.map((count, offset) => {
    const day = new Date(now.getTime() + offset * 86400000);
    return { label: offset ? WEEKDAYS[day.getDay()] : "Today", count, mark: offset === 0 };
  });
}

function showHome(plan) {
  stopTimer();
  document.body.classList.remove("split");
  const left = plan.items.length;
  const total = left + plan.done;
  const share = total ? plan.done / total : 0;
  const date = `${WEEKDAYS[new Date(`${today()}T12:00:00`).getDay()].toUpperCase()} ${today()}`;
  // Due today per topic, by the topic's name.
  const perUnit = new Map();
  for (const item of plan.items) {
    const name = state.data.units.find((unit) => unit.code === item.unit)?.name || item.unit;
    perUnit.set(name, (perUnit.get(name) || 0) + 1);
  }
  const exam = nextExam();
  const away = exam ? daysBetween(today(), exam.date) : 0;
  // Reviews are items seen before and due again; new items have never been
  // practised. The topic pages and "$ reviews --next 7d" count reviews only.
  const reviews = plan.items.filter((item) => item.reason === "review").length;
  const fresh = left - reviews;
  $("#card").innerHTML = `
    <div class="dash">
      <div class="dim">${date} · LEFT</div>
      <div class="big"><span class="count">${left}</span><span class="of">/${total} items</span></div>
      <div class="dim split-count">${reviews} review${reviews === 1 ? "" : "s"} due · ${fresh} new</div>
      <div class="blocks">${bar(share)} <span class="dim">${Math.round(share * 100)}%</span></div>
      <div class="dim">~${Math.round(plan.minutes)} min</div>
      <button type="button" id="start" class="go">&gt; ${plan.done ? "CONTINUE" : "START"} PRACTICE <span aria-hidden="true">↵</span></button>
      <div class="styles" role="group" aria-label="Practice style">
        <button type="button" data-style="quiz">[ Quiz ]</button><button type="button" data-style="flash">[ Cards ]</button>
      </div>
      ${
        exam
          ? `<div class="exam"><div><div class="tag">[TARGET]</div><div class="name">${escape(exam.name || exam.code)}</div>
             <div class="dim">${escape(exam.date)}</div></div>
             <div class="left">${away ? `T-${away}d` : "TODAY"}</div></div>`
          : ""
      }
      <div class="panel units"><div class="cmd">$ plan --today  # reviews + new</div>${rows([...perUnit].map(([label, count]) => ({ label, count })))}</div>
      <div class="panel"><div class="cmd">$ reviews --due --next 7d</div>${rows(forecast(plan))}</div>
      <div class="binary" aria-hidden="true">01001011 01000010 00100000 01010011 01010100 01010101 01000100 01011001</div>
    </div>`;
  $("#start").addEventListener("click", showNext);
  const styles = [...document.querySelectorAll(".styles button")];
  const mark = () => {
    for (const button of styles) button.setAttribute("aria-pressed", String(button.dataset.style === (state.settings.style || "quiz")));
  };
  for (const button of styles) {
    button.addEventListener("click", () => {
      state.settings.style = button.dataset.style;
      saveSettings();
      mark();
    });
  }
  mark();
}

// ---------------------------------------------------------------- cards

function itemById(id) {
  return state.data.items.find((item) => item.id === id);
}

// ---------------------------------------------------------------- time and the note

/// The time for one question, as the scheduler counts it (kb-sched's Config).
const SECONDS = { mcq: 60, numeric: 180, written: 900, code: 900, card: 30 };
/// As a card: only the time to recall the answer, not to write it out.
const FLASH_SECONDS = { mcq: 20, numeric: 60, written: 120, code: 120, card: 30 };

const flashing = () => Boolean(state.deck) || state.settings?.style === "flash";

function stopTimer() {
  clearInterval(state.timer);
  state.timer = null;
}

/// Counts down the question's time beside the progress bar. When it is up and
/// the answer is not shown yet, a button offers the item's note.
function startTimer(article, item, note) {
  stopTimer();
  const clock = article.querySelector(".timer");
  let end = Date.now() + ((flashing() ? FLASH_SECONDS : SECONDS)[item.type] || 120) * 1000;
  const mmss = (seconds) => `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
  let offered = false;
  const tick = () => {
    // The time stands still while another tab (Mistakes, Settings) is open.
    if ($("#today")?.hidden) {
      end += 1000;
      return;
    }
    const left = Math.round((end - Date.now()) / 1000);
    clock.textContent = left > 0 ? `T-${mmss(left)}` : `TIME UP +${mmss(-left)}`;
    clock.classList.toggle("over", left <= 0);
    if (left <= 0 && !offered && note && !article.dataset.revealed) {
      offered = true;
      const peek = document.createElement("button");
      peek.type = "button";
      peek.className = "peek";
      peek.innerHTML = "&gt; Time's up: open the note, key words highlighted";
      peek.addEventListener("click", () => {
        article.dataset.peeked = "1";
        peek.remove();
        openNote(article, item, note);
      });
      article.querySelector(".work").before(peek);
    }
  };
  tick();
  state.timer = setInterval(tick, 1000);
}

/// Picks the phrases worth marking in a note whose text is `text`: found 1
/// to 8 times (more is a word of the whole topic), ranked by length, by how
/// rare they are in the note, and twice as high when in `boost` (the rubric's
/// points). At most `limit` of them.
export function rankPhrases(phrases, text, boost = new Set(), limit = 15) {
  const all = text.normalize("NFC");
  return phrases
    .map((phrase) => {
      const found = (all.match(edge(phrasePattern([phrase]))) || []).length;
      const words = phrase.split(" ").length;
      return { phrase, found, score: (words * (boost.has(phrase) ? 2 : 1)) / found };
    })
    .filter((entry) => entry.found >= 1 && entry.found <= 8)
    .sort((a, b) => b.score - a.score || b.phrase.length - a.phrase.length)
    .slice(0, limit)
    .map((entry) => entry.phrase);
}

/// Wraps the best of the phrases (rankPhrases) found in `root`'s text in
/// <mark>, outside the title, the section headings, the draft notice and
/// math. Returns the marks.
function highlight(root, phrases, boost) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: (node) =>
      node.parentElement.closest("h1, h2, blockquote, .katex, mark, script, style") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT,
  });
  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  const kept = rankPhrases(phrases, nodes.map((node) => node.nodeValue).join(" "), boost);
  if (!kept.length) return [];
  const pattern = edge(phrasePattern(kept));
  for (const node of nodes) {
    const text = node.nodeValue.normalize("NFC");
    pattern.lastIndex = 0;
    if (!pattern.test(text)) continue;
    pattern.lastIndex = 0;
    const parts = document.createDocumentFragment();
    let from = 0;
    let last = null;
    for (const match of text.matchAll(pattern)) {
      const gap = text.slice(from, match.index);
      if (last && /^\s+$/.test(gap)) {
        // Phrases next to each other make one mark.
        last.textContent += gap + match[0];
      } else {
        parts.append(gap);
        last = document.createElement("mark");
        last.textContent = match[0];
        parts.append(last);
      }
      from = match.index + match[0].length;
    }
    parts.append(text.slice(from));
    node.replaceWith(parts);
  }
  return [...root.querySelectorAll("mark")];
}

/// Opens the item's note beside the answer: a column on a wide screen, a
/// panel between the question and the answer on a phone. The answer's key
/// phrases are highlighted; ↓ goes from one to the next.
async function openNote(article, item, note) {
  const wrap = article.parentElement;
  if (wrap.querySelector(".note-panel")) return;
  const panel = document.createElement("aside");
  panel.className = "note-panel";
  panel.innerHTML = `
    <div class="bar"><span class="title">&gt; ${escape(note.title)}</span><span class="count"></span>
      <button type="button" class="next" title="Next key word">↓ next</button>
      <button type="button" class="close" title="Close the note">[x]</button></div>
    <div class="body"><p class="hint">Opening the note…</p></div>`;
  if (matchMedia("(min-width: 900px)").matches) {
    wrap.classList.add("with-note");
    wrap.prepend(panel);
    document.body.classList.add("split");
  } else {
    article.querySelector(".work").before(panel);
  }
  const body = panel.querySelector(".body");
  panel.querySelector(".close").addEventListener("click", () => {
    panel.remove();
    wrap.classList.remove("with-note");
    document.body.classList.remove("split");
  });
  try {
    const page = new URL(`../${note.page}`, location.href);
    const response = await fetch(page);
    if (!response.ok) throw new Error(String(response.status));
    const doc = new DOMParser().parseFromString(await response.text(), "text/html");
    const main = doc.querySelector("main");
    if (!main) throw new Error("no <main>");
    for (const node of main.querySelectorAll("script, style, nav")) node.remove();
    for (const link of main.querySelectorAll("a[href]")) {
      if (link.classList.contains("header")) link.removeAttribute("href");
      else {
        link.href = new URL(link.getAttribute("href"), page).href;
        link.target = "_blank";
        link.rel = "noopener";
      }
    }
    body.replaceChildren(...main.childNodes);
  } catch (error) {
    body.innerHTML = `<p class="error">Could not open the note (${escape(error.message)}).</p>`;
    return;
  }
  let marks = highlight(body, keyPhrases(item), new Set(keyPhrases({ type: item.type, rubric: item.rubric })));
  let label = "answer key words";
  if (!marks.length) {
    marks = highlight(body, keyPhrases(item, true));
    label = "question key words";
  }
  panel.querySelector(".count").textContent = `${marks.length} ${label}`;
  let at = -1;
  const next = () => {
    if (!marks.length) return;
    marks[at]?.classList.remove("current");
    at = (at + 1) % marks.length;
    marks[at].classList.add("current");
    body.scrollTop = marks[at].offsetTop - body.clientHeight / 3;
  };
  panel.querySelector(".next").addEventListener("click", next);
  panel.querySelector(".next").disabled = !marks.length;
  next();
}

function showNext() {
  const card = $("#card");
  stopTimer();
  document.body.classList.remove("split");
  const planned = state.queue.shift();
  if (!planned) {
    showDone();
    return;
  }
  const item = itemById(planned.id);
  const note = state.data.notes[item.note];
  const unit = state.data.units.find((entry) => entry.code === item.unit);
  const left = state.queue.length;
  const total = state.done + left + 1;
  card.innerHTML = `
    <div class="question">
    <article class="item">
      <div class="progress">${bar(state.done / total, 16)} <span>${String(state.done + 1).padStart(2, "0")}/${String(total).padStart(2, "0")}</span><span class="timer"></span></div>
      <div class="meta">
        <span>${escape(unit?.name || item.unit)} // ${planned.reason === "review" ? "REVIEW" : "NEW"}${left ? ` // ${left} left` : ""}${flashing() || item.type === "card" ? " // CARD" : ""}</span>
        ${note ? `<a class="note-link" href="../${escape(note.page)}" target="_blank" rel="noopener" hidden>&gt; ${escape(note.title)}</a>` : ""}
      </div>
      <div class="prompt">${markdown(item.prompt)}</div>
      <div class="work"></div>
      <div class="answer" hidden></div>
      <div class="ratings" hidden></div>
      <p class="actions"><button type="button" class="flag">Report a problem</button></p>
    </article>
    </div>`;
  const article = card.querySelector("article");
  article.querySelector(".flag").addEventListener("click", () => flag(item));
  article.querySelector(".note-link")?.addEventListener("click", (event) => {
    // A plain tap opens the note beside the answer; Ctrl/⌘ keeps a new tab.
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    openNote(article, item, note);
  });
  const reveal = (suggested, given) => showAnswer(article, item, planned, suggested, given);
  // A card is a card in either style; an item of a type this page does not
  // know (a newer build) is shown as one too, rather than not at all.
  const show = { mcq: showMcq, numeric: showNumeric, written: showWritten, code: showCode }[item.type];
  if (flashing() || !show) showFlash(article, item, reveal);
  else show(article, item, reveal, planned);
  startTimer(article, item, note);
  card.scrollIntoView({ block: "start" });
}

/// An item as a card: the question on its front, to answer from memory
/// (no options to pick from); turned over (tap, Space or Enter), its back
/// shows the answer (a card's own back, in Markdown), then the ratings as
/// for any item.
function showFlash(article, item, reveal) {
  article.classList.add("flash");
  const work = article.querySelector(".work");
  work.innerHTML = `<button type="button" class="flip">↻ SHOW ANSWER <small>Space</small></button>`;
  work.querySelector(".flip").addEventListener("click", () => {
    if (article.dataset.revealed) return;
    article.classList.add("flipped");
    let back = "";
    if (item.type === "mcq") back = `<p class="back-answer">${markdownLine(item.options[item.answer])}</p>`;
    if (item.type === "numeric") back = `<p class="back-answer">${escape(item.answer)}${item.answer_unit ? ` ${escape(item.answer_unit)}` : ""}</p>`;
    if (item.type === "code") back = `<p class="hint">Do this one on a computer, run the tests, then mark it yourself.</p>`;
    if (item.type === "card") back = `<div class="back-text">${markdown(item.back)}</div>`;
    work.innerHTML = `<div class="back"><div class="side">// BACK</div>${back}</div>`;
    reveal(null, "(card)");
  });
}

function showMcq(article, item, reveal, planned) {
  // A retry gets a new order, so the place of the answer is not remembered.
  const order = shuffled(item.options.length, item.id + today() + (planned.again ? "again" : ""));
  const list = document.createElement("ol");
  list.className = "options";
  for (const index of order) {
    const entry = document.createElement("li");
    const button = document.createElement("button");
    button.type = "button";
    button.innerHTML = markdownLine(item.options[index]);
    button.addEventListener("click", () => {
      for (const other of list.querySelectorAll("button")) other.disabled = true;
      const right = index === item.answer;
      button.classList.add(right ? "right" : "wrong");
      list.querySelectorAll("button")[order.indexOf(item.answer)].classList.add("right");
      reveal(right ? 3 : 1, item.options[index]);
    });
    entry.append(button);
    list.append(entry);
  }
  article.querySelector(".work").append(list);
}

function showNumeric(article, item, reveal) {
  const work = article.querySelector(".work");
  work.innerHTML = `
    <form class="numeric">
      <input type="text" inputmode="decimal" class="value" placeholder="Result" autocomplete="off" required>
      ${item.answer_unit ? `<input type="text" class="unit" placeholder="Unit" autocomplete="off">` : ""}
      <button type="submit" class="primary">Check</button>
    </form>`;
  const form = work.querySelector("form");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const value = form.querySelector(".value").value;
    const unit = form.querySelector(".unit")?.value || "";
    const { valueRight, unitRight } = checkNumeric(item, value, unit);
    for (const field of form.elements) field.disabled = true;
    const result = document.createElement("p");
    result.className = `result ${valueRight && unitRight ? "right" : "wrong"}`;
    result.textContent =
      valueRight && unitRight ? "Right." : valueRight ? "Right value, wrong unit." : `Not quite: the answer is ${item.answer}${item.answer_unit ? ` ${item.answer_unit}` : ""}.`;
    work.append(result);
    reveal(valueRight ? (unitRight ? 3 : 2) : 1, `${value} ${unit}`.trim());
  });
}

function showWritten(article, item, reveal) {
  const work = article.querySelector(".work");
  work.innerHTML = `
    <p class="hint">Write your answer first (about 15 minutes), then look at the model answer.</p>
    <textarea placeholder="Your answer…"></textarea>
    <label><input type="checkbox" class="paper"> I wrote it on paper</label>
    <p class="actions"><button type="button" class="primary show" disabled>Show the model answer</button></p>`;
  const text = work.querySelector("textarea");
  const paper = work.querySelector(".paper");
  const show = work.querySelector(".show");
  const update = () => {
    show.disabled = !text.value.trim() && !paper.checked;
  };
  text.addEventListener("input", update);
  paper.addEventListener("change", update);
  show.addEventListener("click", async () => {
    if (show.disabled) return;
    show.disabled = true;
    // The answer is kept before the model answer is shown.
    const at = localTime(new Date(), true);
    if (text.value.trim()) await put("answers", [{ id: `${item.id}|${at}`, item: item.id, at, text: text.value }]);
    scheduleSync();
    text.readOnly = true;
    paper.disabled = true;
    show.hidden = true;
    reveal(null, text.value.trim() ? text.value.slice(0, 300) : "(on paper)");
  });
}

function showCode(article, item, reveal) {
  const work = article.querySelector(".work");
  work.innerHTML = `
    <p class="hint">Do it on a computer${item.language ? ` (${escape(item.language)})` : ""}${item.answer_file ? `: write it in <code>${escape(item.answer_file)}</code>` : ""}, run the tests, then mark it yourself.</p>
    <p class="actions"><button type="button" class="primary">Done</button></p>`;
  work.querySelector("button").addEventListener("click", (event) => {
    event.target.hidden = true;
    reveal(null, "");
  });
}

function showAnswer(article, item, planned, suggested, given) {
  // The time stops where it is; the note can be opened from now on.
  stopTimer();
  article.dataset.revealed = "1";
  article.querySelector(".peek")?.remove();
  const noteLink = article.querySelector(".note-link");
  if (noteLink) noteLink.hidden = false;
  const peeked = Boolean(article.dataset.peeked);
  const answer = article.querySelector(".answer");
  const parts = [];
  if (peeked) parts.push(`<p class="hint">You opened the note before answering: the suggested rating is "Hard" at most.</p>`);
  if (item.type === "written") {
    parts.push(`<h3>Model answer</h3>${markdown(item.model_answer)}`);
    if (item.rubric?.length) {
      parts.push(
        `<h3>Marking guide: tick the points you had</h3><ul class="rubric">${item.rubric
          .map((point, index) => `<li><label><input type="checkbox" data-index="${index}"> <span>${markdownLine(point)}</span></label></li>`)
          .join("")}</ul>`,
      );
    }
  }
  if (item.type === "numeric" && item.hint) parts.push(`<p class="hint">${markdown(item.hint)}</p>`);
  if (item.explanation) parts.push(`<h3>Explanation</h3>${markdown(item.explanation)}`);
  answer.innerHTML = parts.join("");
  answer.hidden = !parts.length;

  const ratings = article.querySelector(".ratings");
  ratings.innerHTML = RATINGS.map(
    (rating, index) =>
      `<button type="button" data-rating="${rating.value}"><kbd>${rating.value}</kbd> ${rating.label}${planned.next ? `<small>${days(planned.next[index])}</small>` : ""}</button>`,
  ).join("");
  ratings.hidden = false;
  const suggest = (value) => {
    if (peeked) value = Math.min(value, 2);
    for (const button of ratings.querySelectorAll("button")) button.classList.toggle("suggested", Number(button.dataset.rating) === value);
  };
  if (item.type === "written" && item.rubric?.length) {
    const boxes = [...answer.querySelectorAll(".rubric input")];
    const score = () => {
      const share = boxes.filter((box) => box.checked).length / boxes.length;
      suggest(share === 1 ? 3 : share >= 0.6 ? 2 : 1);
    };
    for (const box of boxes) box.addEventListener("change", score);
    score();
  } else if (suggested) {
    suggest(suggested);
  }
  for (const button of ratings.querySelectorAll("button")) {
    button.addEventListener("click", () => {
      // One rating per showing: a double tap must not skip the next item.
      for (const other of ratings.querySelectorAll("button")) other.disabled = true;
      rate(item, planned, Number(button.dataset.rating), given);
    });
  }
}

async function rate(item, planned, rating, given) {
  const at = localTime(new Date(), true);
  await put("events", [{ id: `${item.id}|${at}|${rating}`, item: item.id, at, rating }]);
  scheduleSync();
  if (rating === 1) {
    await put("errors", [{ id: `${item.id}|${at}`, item: item.id, at, given: given || "" }]);
    // Asked once more at the end of today's session.
    if (!state.again.has(item.id)) {
      state.again.add(item.id);
      state.queue.push({ ...planned, reason: "review", again: true, next: [1, 1, 1, 1] });
    }
  }
  state.done += 1;
  showNext();
}

async function flag(item) {
  const reason = window.prompt("What is wrong with this item? (it will not be shown again)");
  if (reason === null) return;
  await put("flags", [{ id: item.id, item: item.id, at: localTime(), reason }]);
  scheduleSync();
  showNext();
}

async function showDone() {
  stopTimer();
  document.body.classList.remove("split");
  if (state.deck) {
    $("#card").innerHTML = `
      <div class="done">
        <div class="dim">$ deck --status</div>
        <h2>Done: ${state.done} card${state.done === 1 ? "" : "s"}_</h2>
        <p class="hint">${escape(state.deck.title)}</p>
        <p><a class="go" href="index.html">&gt; TODAY'S PRACTICE</a></p>
      </div>`;
    return;
  }
  const plan = await makePlan();
  $("#summary").textContent = "";
  $("#card").innerHTML = `
    <div class="done">
      <div class="dim">$ today --status</div>
      <h2>${state.done || plan.done ? "Done for today_" : state.data.items.length ? "Nothing left for today_" : "No reviewed items yet_"}</h2>
      <p class="hint">${
        state.data.items.length
          ? `${plan.done} done today. Look over the Mistakes tab, and write the Summary Section of the notes you practised from memory.`
          : "Items show here once they are reviewed (status = reviewed)."
      }</p>
      <div class="panel"><div class="cmd">$ reviews --due --next 7d</div>${rows(forecast(plan))}</div>
    </div>`;
}

// ---------------------------------------------------------------- other views

async function showErrors() {
  const errors = (await all("errors")).sort((a, b) => b.at.localeCompare(a.at)).slice(0, 100);
  $("#error-list").innerHTML =
    errors
      .map((error) => {
        const item = itemById(error.item);
        const note = item && state.data.notes[item.note];
        return `<li><div class="when">${escape(error.at.slice(0, 16).replace("T", " "))}${note ? ` · <a href="../${escape(note.page)}">${escape(note.title)}</a>` : ""}</div>
          ${item ? markdown(item.prompt) : `<p>${escape(error.item)}</p>`}
          ${error.given ? `<p class="hint">You answered: ${escape(error.given)}</p>` : ""}</li>`;
      })
      .join("") || '<li class="empty">No mistakes yet.</li>';
  const flags = await all("flags");
  $("#flag-list").innerHTML =
    flags.map((entry) => `<li><code>${escape(entry.item)}</code>: ${escape(entry.reason || "")}</li>`).join("") || '<li class="empty">No items reported.</li>';
}

function showSettings() {
  const { settings, data } = state;
  $("#cfg-minutes").value = settings.minutes;
  $("#cfg-new").value = settings.max_new;
  $("#cfg-written").value = settings.written_per_day;
  $("#sync-url").value = state.sync?.url || "";
  $("#sync-key").value = "";
  $("#sync-key").placeholder = state.sync ? "(saved on this device)" : "Sync key";
  $("#sync-off").hidden = !state.sync;
  const body = $("#unit-table tbody");
  body.innerHTML = data.units
    .map((unit) => {
      const own = settings.units[unit.code] || {};
      const count = data.items.filter((item) => item.unit === unit.code).length;
      return `<tr data-code="${escape(unit.code)}">
        <td>${escape(unit.name || unit.code)}<br><small class="hint">${escape(unit.code)} · ${count} item${count === 1 ? "" : "s"}</small></td>
        <td><input type="number" class="weight" min="0" max="10" step="0.5" value="${own.weight ?? unit.weight ?? 1}"></td>
        <td><input type="date" class="exam" value="${escape(own.exam || "")}"></td></tr>`;
    })
    .join("");
}

function clamp(field, whole = true) {
  if (field.value.trim() === "") return null;
  let value = Number(field.value);
  if (!Number.isFinite(value)) return null;
  if (whole) value = Math.floor(value);
  if (field.min !== "") value = Math.max(Number(field.min), value);
  if (field.max !== "") value = Math.min(Number(field.max), value);
  return value;
}

function bindSettings() {
  // A whole number within the field's own min and max; an empty field keeps
  // the setting as it was.
  const number = (selector, key) =>
    $(selector).addEventListener("change", async (event) => {
      const field = event.target;
      const value = clamp(field);
      if (value === null) {
        field.value = state.settings[key];
        return;
      }
      field.value = value;
      state.settings[key] = value;
      await saveSettings();
    });
  number("#cfg-minutes", "minutes");
  number("#cfg-new", "max_new");
  number("#cfg-written", "written_per_day");
  $("#unit-table").addEventListener("change", async (event) => {
    const row = event.target.closest("tr");
    if (!row) return;
    const own = (state.settings.units[row.dataset.code] ||= {});
    if (event.target.classList.contains("weight")) {
      const weight = clamp(event.target, false);
      if (weight === null) {
        event.target.value = own.weight ?? 1;
        return;
      }
      own.weight = weight;
    }
    if (event.target.classList.contains("exam")) own.exam = event.target.value || undefined;
    await saveSettings();
  });
  $("#sync-on").addEventListener("click", async () => {
    const url = $("#sync-url").value.trim();
    const key = $("#sync-key").value.trim() || state.sync?.key || "";
    // https, or a Worker run on this computer (wrangler dev).
    if (!/^(https:\/\/[^\s/?#]+|http:\/\/(localhost|127\.0\.0\.1)(:\d+)?)\/?$/.test(url) || key.length < 24) {
      syncStatus("Needs the Worker's https://… address (no path) and its key (24 characters or more).");
      return;
    }
    // Let a sync still running finish first: it keeps its own address.
    await syncing?.catch(() => {});
    // Another address is another log: read it from the start, and send it
    // everything this device has, the settings included.
    const moved = state.sync?.url !== url;
    state.sync = { url, key, since: moved ? 0 : state.sync.since };
    if (moved) {
      for (const store of Object.keys(KINDS)) {
        const rows = (await all(store)).filter((row) => row.pushed === true && !row.local_only);
        if (rows.length) await put(store, rows.map((row) => ({ ...row, pushed: false })));
      }
      if (state.settingsChangedAt) state.settingsPushed = false;
    }
    await put("settings", [{ id: "sync", value: state.sync }]);
    $("#sync-key").value = "";
    syncStatus("Syncing…");
    try {
      await sync();
      showSettings();
    } catch {
      // The status line says why.
    }
  });
  $("#sync-off").addEventListener("click", async () => {
    state.sync = null;
    await put("settings", [{ id: "sync", value: null }]);
    showSettings();
    syncStatus("Sync is off. The key was removed from this device; the progress stays here.");
  });
  $("#export").addEventListener("click", exportData);
  $("#import").addEventListener("change", (event) => event.target.files[0] && importData(event.target.files[0]));
}

// The file holds the records, not this device's sync marks.
const strip = (rows) => rows.map(({ pushed, local_only, ...row }) => row);

async function exportData() {
  const content = {
    kind: "kb-progress",
    version: 1,
    exported_at: localTime(),
    events: strip(await all("events")),
    answers: strip(await all("answers")),
    errors: strip(await all("errors")),
    flags: strip(await all("flags")),
    settings: state.settings,
  };
  const blob = new Blob([JSON.stringify(content, null, 1)], { type: "application/json" });
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `kb-progress-${today()}.json`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  $("#data-status").textContent = `Exported ${content.events.length} reviews.`;
}

// Import merges: records are keyed by item and time, so importing the same
// file twice, or a file from another device, adds only what is new.
export async function importData(file) {
  const status = $("#data-status");
  try {
    const content = JSON.parse(await file.text());
    if (content.kind !== "kb-progress" || content.version !== 1) throw new Error("not a progress file (kb-progress, version 1)");
    const valid = (record) => record && typeof record.item === "string" && typeof record.at === "string";
    const events = (content.events || []).filter((event) => valid(event) && [1, 2, 3, 4].includes(event.rating));
    const keyed = (records, key) => (records || []).filter(valid).map((record) => ({ ...record, id: key(record) }));
    await put("events", events.map((event) => ({ item: event.item, at: event.at, rating: event.rating, id: `${event.item}|${event.at}|${event.rating}` })));
    await put("answers", keyed(content.answers, (record) => `${record.item}|${record.at}`));
    await put("errors", keyed(content.errors, (record) => `${record.item}|${record.at}`));
    await put("flags", keyed(content.flags, (record) => record.item));
    // Settings: the daily numbers and each topic's weight and target date,
    // taken from the file where it has them.
    const imported = content.settings && typeof content.settings === "object" ? content.settings : {};
    for (const key of ["minutes", "max_new", "written_per_day"]) {
      if (Number.isInteger(imported[key]) && imported[key] >= 0) state.settings[key] = imported[key];
    }
    for (const [code, own] of Object.entries(imported.units || {})) {
      if (!own || typeof own !== "object") continue;
      const mine = (state.settings.units[code] ||= {});
      if (typeof own.weight === "number" && own.weight >= 0) mine.weight = own.weight;
      if (typeof own.exam === "string" && /^\d{4}-\d{2}-\d{2}$/.test(own.exam)) mine.exam = own.exam;
    }
    await saveSettings();
    status.textContent = `Imported ${events.length} reviews and the settings.`;
    await startToday();
  } catch (error) {
    status.textContent = `Could not import: ${error.message}`;
  }
}

/// Keys for the card on screen: Space or Enter turns a card over, 1 to 4
/// rate the answer shown (Again, Hard, Good, Easy).
function bindKeys() {
  document.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    // Not while typing. A ticked rubric box or a chosen option keeps the
    // focus, and 1 to 4 still rate from there.
    if (event.target.closest?.("textarea:not([readonly]), select, [contenteditable], input:not([type=checkbox]):not([disabled])")) return;
    const article = document.querySelector("#card article.item");
    if (!article || $("#today")?.hidden) return;
    if ((event.key === " " || event.key === "Enter") && article.classList.contains("flash") && !article.dataset.revealed) {
      // Space or Enter on another button or link does what it does there.
      if (event.target.closest?.("button, a, input") && !event.target.matches?.("button.flip")) return;
      event.preventDefault();
      article.querySelector(".flip")?.click();
    } else if (/^[1-4]$/.test(event.key) && article.dataset.revealed) {
      const button = article.querySelector(`.ratings button[data-rating="${event.key}"]:not(:disabled)`);
      if (button) {
        event.preventDefault();
        button.click();
      }
    }
  });
}

/// Back on the Today tab from another one: a note's deck goes on where it
/// was (started again, it would show the cards already rated), and so does
/// today's session while a card is on screen, unless a setting changed.
function keepSession() {
  if (state.deck) return true;
  return Boolean(document.querySelector("#card article.item")) && !state.replan;
}

function bindViews() {
  for (const button of document.querySelectorAll("nav button")) {
    button.addEventListener("click", async () => {
      for (const other of document.querySelectorAll("nav button")) other.removeAttribute("aria-current");
      button.setAttribute("aria-current", "page");
      for (const view of document.querySelectorAll(".view")) view.hidden = view.id !== button.dataset.view;
      if (button.dataset.view === "errors") await showErrors();
      if (button.dataset.view === "settings") showSettings();
      if (button.dataset.view === "today" && !keepSession()) await startToday();
    });
  }
}

// ---------------------------------------------------------------- start

async function main() {
  if ("serviceWorker" in navigator) navigator.serviceWorker.register("../sw.js").catch(() => {});
  try {
    const [data, scheduler, settings] = await Promise.all([
      fetch("questions.json").then((response) => {
        if (!response.ok) throw new Error(`questions.json: ${response.status}`);
        return response.json();
      }),
      loadScheduler(new URL("kb_sched.wasm", import.meta.url)),
      loadSettings(),
    ]);
    Object.assign(state, { data, scheduler, settings });
    bindViews();
    bindSettings();
    bindKeys();
    // What the other devices did, before the day is planned.
    if (state.sync) {
      $("#summary").textContent = "Syncing…";
      await sync().catch(() => {});
    }
    await startToday();
    addEventListener("online", () => sync().catch(() => {}));
    document.addEventListener("visibilitychange", () => document.visibilityState === "hidden" && state.sync && sync().catch(() => {}));
  } catch (error) {
    $("#summary").innerHTML = `<span class="error">Could not open the practice page: ${escape(error.message)}</span>`;
  }
}

if (!globalThis.KB_PRACTICE_NO_START) main();
