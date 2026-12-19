//! The daily practice plan, the same in the `kb` CLI and on the study site
//! (built for WebAssembly).
//!
//! Progress is an append-only list of review events (item, time, rating).
//! Each card's memory is found by replaying its events through FSRS-5, so
//! two devices that hold the same events agree on what is due.
//!
//! The plan for a day, following the 60-minute session:
//! - Due reviews come first, the least remembered first, then more weight
//!   for courses with an exam soon. Reviews may use the whole practice time;
//!   what does not fit is the backlog, counted but not shown, so a missed
//!   week does not turn into a wall of reviews.
//! - New items fill the time left, at most `max_new`, shared between courses
//!   by weight (a course's `weight` times its exam boost).
//! - At most `written_per_day` written answers a day.
//! - The plan is interleaved: no two items of the same note in a row when
//!   another note can go between.
//! - No interval runs past a course's next exam: a card that would be due
//!   after it is due the day before it instead.

pub mod date;
pub mod fsrs;
#[cfg(target_arch = "wasm32")]
mod wasm;

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Mcq,
    Numeric,
    Written,
    Code,
    /// A flashcard: recall, flip, rate.
    Card,
}

/// A reviewed practice item, in the order of the course's notes.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Item {
    pub id: String,
    pub unit: String,
    pub note: String,
    #[serde(rename = "type")]
    pub kind: Kind,
}

/// A course: its code, its share of practice and its next exam.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Unit {
    pub code: String,
    #[serde(default = "one")]
    pub weight: f64,
    /// The next exam, "YYYY-MM-DD".
    #[serde(default)]
    pub exam: Option<String>,
}

fn one() -> f64 {
    1.0
}

/// One review: the item, when (an ISO time with the device's local offset,
/// or a date), and the rating, 1 Again, 2 Hard, 3 Good, 4 Easy.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Event {
    pub item: String,
    pub at: String,
    pub rating: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    /// Retention FSRS schedules for (0.7 to 0.97).
    pub retention: f64,
    pub max_new: usize,
    /// Minutes for practice items in a day: reviews first, then new items.
    pub minutes: f64,
    pub written_per_day: usize,
    /// An exam within this many days gives its course more weight.
    pub exam_window_days: i64,
    /// Minutes an item of each kind takes, for fitting the day.
    pub minutes_mcq: f64,
    pub minutes_numeric: f64,
    pub minutes_written: f64,
    pub minutes_code: f64,
    pub minutes_card: f64,
}

impl Default for Config {
    fn default() -> Self {
        // 15' reviews + 5' preview + 15' mixed problems or one written answer.
        Config {
            retention: 0.9,
            max_new: 20,
            minutes: 35.0,
            written_per_day: 1,
            exam_window_days: 21,
            minutes_mcq: 1.0,
            minutes_numeric: 3.0,
            minutes_written: 15.0,
            minutes_code: 15.0,
            minutes_card: 0.5,
        }
    }
}

impl Config {
    fn minutes_of(&self, kind: Kind) -> f64 {
        match kind {
            Kind::Mcq => self.minutes_mcq,
            Kind::Numeric => self.minutes_numeric,
            Kind::Written => self.minutes_written,
            Kind::Code => self.minutes_code,
            Kind::Card => self.minutes_card,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Input {
    /// "YYYY-MM-DD", the device's local date.
    pub today: String,
    pub items: Vec<Item>,
    #[serde(default)]
    pub units: Vec<Unit>,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub config: Config,
}

/// A card's state after its events.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Card {
    pub id: String,
    pub stability: f64,
    pub difficulty: f64,
    /// The days of the first and the last review.
    pub first: String,
    pub last: String,
    pub due: String,
    pub reviews: usize,
    pub lapses: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Planned {
    pub id: String,
    pub unit: String,
    pub note: String,
    #[serde(rename = "type")]
    pub kind: Kind,
    /// "review" or "new".
    pub reason: &'static str,
    /// For a review: the day it was due and the recall chance today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retrievability: Option<f64>,
    /// Days to the next review for each rating, Again to Easy, if rated today.
    pub next: [i64; 4],
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Plan {
    pub today: String,
    pub items: Vec<Planned>,
    /// Reviews due today or before, and how many did not fit (the backlog).
    pub due: usize,
    pub backlog: usize,
    /// New items not yet seen, and how many are in the plan.
    pub unseen: usize,
    pub new: usize,
    pub minutes: f64,
    /// Items already practised today, and their minutes: they count against
    /// the day's minutes, new items and written answers, so opening the plan
    /// again the same day gives only what is left.
    pub done: usize,
    pub done_minutes: f64,
    /// Due reviews per day for the next 7 days, today first.
    pub forecast: Vec<usize>,
    /// Problems with the input that were skipped, such as an event for an
    /// item that no longer exists.
    pub notes: Vec<String>,
}

/// Replays events into cards: one per item that has been reviewed.
pub fn cards(items: &[Item], units: &[Unit], events: &[Event], today: i64, config: &Config) -> (BTreeMap<String, Card>, Vec<String>) {
    let unit_of: HashMap<&str, &str> = items.iter().map(|item| (item.id.as_str(), item.unit.as_str())).collect();
    let exams = exam_days(units, today);
    let mut notes = Vec::new();
    let mut by_item: BTreeMap<&str, Vec<(i64, usize, u8)>> = BTreeMap::new();
    let mut unknown = 0;
    for (order, event) in events.iter().enumerate() {
        let Some(day) = date::parse(&event.at) else {
            notes.push(format!("an event of {} has no date: {}", event.item, event.at));
            continue;
        };
        if !(1..=4).contains(&event.rating) {
            notes.push(format!("an event of {} has rating {}, not 1 to 4", event.item, event.rating));
            continue;
        }
        if !unit_of.contains_key(event.item.as_str()) {
            unknown += 1;
            continue;
        }
        by_item.entry(event.item.as_str()).or_default().push((day, order, event.rating));
    }
    if unknown > 0 {
        notes.push(format!("{unknown} events are for items no longer practised"));
    }
    let mut out = BTreeMap::new();
    for (id, mut list) in by_item {
        // Events in time order; the same day keeps the order they came in.
        list.sort_by_key(|&(day, order, _)| (day, order));
        let mut memory: Option<fsrs::Memory> = None;
        let (mut last, mut lapses) = (0, 0);
        let first = list[0].0;
        for &(day, _, rating) in &list {
            memory = Some(match memory {
                None => fsrs::first(rating),
                Some(memory) => {
                    // Forgetting a card already learnt; Again on the first sight is not a lapse.
                    lapses += usize::from(rating == 1);
                    fsrs::next(memory, day - last, rating)
                }
            });
            last = day;
        }
        let memory = memory.expect("at least one event");
        let exam = exams.get(unit_of[id]).copied();
        let due = due_day(last, memory.stability, config.retention, exam);
        out.insert(
            id.to_string(),
            Card {
                id: id.to_string(),
                stability: memory.stability,
                difficulty: memory.difficulty,
                first: date::format(first),
                last: date::format(last),
                due: date::format(due),
                reviews: list.len(),
                lapses,
            },
        );
    }
    (out, notes)
}

/// The day of the next review: the interval for the target retention, but
/// not past the day before the exam when that is still ahead.
fn due_day(last: i64, stability: f64, retention: f64, exam: Option<i64>) -> i64 {
    let due = last + fsrs::interval(stability, retention);
    match exam {
        Some(exam) if exam - 1 > last && due > exam - 1 => exam - 1,
        _ => due,
    }
}

/// Next exam day per unit, for exams today or later.
fn exam_days(units: &[Unit], today: i64) -> HashMap<&str, i64> {
    units
        .iter()
        .filter_map(|unit| Some((unit.code.as_str(), date::parse(unit.exam.as_deref()?)?)))
        .filter(|&(_, day)| day >= today)
        .collect()
}

/// A unit's weight today: its own weight, up to three times more as its
/// exam comes within the window.
fn weight(unit: Option<&Unit>, exam: Option<i64>, today: i64, window: i64) -> f64 {
    let base = unit.map_or(1.0, |unit| unit.weight).max(0.0);
    match exam {
        Some(exam) if exam - today <= window && window > 0 => base * (1.0 + 2.0 * (window - (exam - today)) as f64 / window as f64),
        _ => base,
    }
}

/// Days to the next review for each rating if the item were rated today.
fn preview(card: Option<&Card>, today: i64, retention: f64, exam: Option<i64>) -> [i64; 4] {
    let mut out = [0; 4];
    for rating in 1..=4u8 {
        let memory = match card {
            None => fsrs::first(rating),
            Some(card) => {
                let last = date::parse(&card.last).unwrap_or(today);
                fsrs::next(fsrs::Memory { stability: card.stability, difficulty: card.difficulty }, today - last, rating)
            }
        };
        out[usize::from(rating) - 1] = due_day(today, memory.stability, retention, exam) - today;
    }
    out
}

/// The plan for `input.today`.
pub fn plan(input: &Input) -> Result<Plan, String> {
    let today = date::parse(&input.today).ok_or_else(|| format!("today is not a date: {}", input.today))?;
    let config = &input.config;
    if !(0.7..=0.97).contains(&config.retention) {
        return Err(format!("retention {} is outside 0.7 to 0.97", config.retention));
    }
    let (cards, mut notes) = cards(&input.items, &input.units, &input.events, today, config);
    let exams = exam_days(&input.units, today);
    let units: HashMap<&str, &Unit> = input.units.iter().map(|unit| (unit.code.as_str(), unit)).collect();
    let weight_of = |code: &str| weight(units.get(code).copied(), exams.get(code).copied(), today, config.exam_window_days);

    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();
    for item in &input.items {
        if seen.insert(item.id.as_str()) {
            items.push(item);
        } else {
            notes.push(format!("item {} is listed twice", item.id));
        }
    }

    // Due reviews, most needed first: lowest recall chance, scaled by weight.
    let mut due: Vec<(&Item, &Card, f64, f64)> = items
        .iter()
        .filter_map(|item| {
            let card = cards.get(&item.id)?;
            let due = date::parse(&card.due)?;
            (due <= today).then(|| {
                let last = date::parse(&card.last).unwrap_or(today);
                let r = fsrs::retrievability((today - last) as f64, card.stability);
                (*item, card, r, (1.0 - r) * weight_of(&item.unit).max(0.01))
            })
        })
        .collect();
    due.sort_by(|a, b| b.3.total_cmp(&a.3).then_with(|| a.0.id.cmp(&b.0.id)));

    // What was practised today already counts against the day.
    let today_text = date::format(today);
    let practised: Vec<&Item> =
        items.iter().copied().filter(|item| cards.get(&item.id).is_some_and(|card| card.last == today_text)).collect();
    let new_today = practised.iter().filter(|item| cards[&item.id].first == today_text).count();
    // Folded from 0.0: an empty f64 sum is -0.0, which would be written as such.
    let done_minutes = practised.iter().map(|item| config.minutes_of(item.kind)).fold(0.0, |sum, minutes| sum + minutes);
    let mut minutes = done_minutes;
    let mut written = practised.iter().filter(|item| item.kind == Kind::Written).count();
    let mut reviews = Vec::new();
    let fits = |minutes: f64, kind: Kind, written: usize| {
        minutes + config.minutes_of(kind) <= config.minutes + 1e-9 && (kind != Kind::Written || written < config.written_per_day)
    };
    for &(item, card, r, _) in &due {
        if fits(minutes, item.kind, written) {
            minutes += config.minutes_of(item.kind);
            written += usize::from(item.kind == Kind::Written);
            let exam = exams.get(item.unit.as_str()).copied();
            reviews.push(Planned {
                id: item.id.clone(),
                unit: item.unit.clone(),
                note: item.note.clone(),
                kind: item.kind,
                reason: "review",
                due: Some(card.due.clone()),
                retrievability: Some((r * 1000.0).round() / 1000.0),
                next: preview(Some(card), today, config.retention, exam),
            });
        }
    }

    // New items: each unit in note order; units take turns by weight.
    let mut queues: BTreeMap<&str, std::collections::VecDeque<&Item>> = BTreeMap::new();
    for item in items.iter().filter(|item| !cards.contains_key(&item.id)) {
        queues.entry(item.unit.as_str()).or_default().push_back(item);
    }
    let unseen = queues.values().map(|queue| queue.len()).sum();
    let mut credit: BTreeMap<&str, f64> = queues.keys().map(|&code| (code, 0.0)).collect();
    let mut fresh = Vec::new();
    while fresh.len() + new_today < config.max_new {
        // Every unit earns its weight; the richest one that can still add an item goes next.
        for (&code, value) in credit.iter_mut() {
            *value += weight_of(code);
        }
        let mut choice = None;
        for (&code, &value) in &credit {
            let queue = &queues[code];
            let Some(position) = queue.iter().position(|item| fits(minutes, item.kind, written)) else { continue };
            if weight_of(code) > 0.0 && choice.is_none_or(|(_, best, _)| value > best) {
                choice = Some((code, value, position));
            }
        }
        let Some((code, _, position)) = choice else { break };
        let item = queues.get_mut(code).and_then(|queue| queue.remove(position)).expect("chosen");
        // Smooth weighted round-robin: the chosen unit pays back the total weight.
        let total: f64 = credit.keys().map(|&code| weight_of(code)).sum();
        *credit.get_mut(code).expect("unit") -= total;
        minutes += config.minutes_of(item.kind);
        written += usize::from(item.kind == Kind::Written);
        let exam = exams.get(item.unit.as_str()).copied();
        fresh.push(Planned {
            id: item.id.clone(),
            unit: item.unit.clone(),
            note: item.note.clone(),
            kind: item.kind,
            reason: "new",
            due: None,
            retrievability: None,
            next: preview(None, today, config.retention, exam),
        });
    }

    let forecast = (0..7)
        .map(|offset| {
            cards
                .values()
                .filter(|card| items.iter().any(|item| item.id == card.id))
                .filter(|card| date::parse(&card.due).is_some_and(|due| if offset == 0 { due <= today } else { due == today + offset }))
                .count()
        })
        .collect();
    let (due_count, shown) = (due.len(), reviews.len());
    let new_count = fresh.len();
    let mut ordered = interleave(reviews);
    ordered.extend(interleave(fresh));
    Ok(Plan {
        today: date::format(today),
        items: ordered,
        due: due_count,
        backlog: due_count - shown,
        unseen,
        new: new_count,
        minutes: ((minutes - done_minutes) * 10.0).round() / 10.0,
        done: practised.len(),
        done_minutes: (done_minutes * 10.0).round() / 10.0,
        forecast,
        notes,
    })
}

/// Reorders a list so that, where possible, no two items of the same note
/// are next to each other, keeping the order otherwise.
fn interleave(mut list: Vec<Planned>) -> Vec<Planned> {
    let mut out: Vec<Planned> = Vec::with_capacity(list.len());
    while !list.is_empty() {
        let previous = out.last().map(|item| item.note.clone());
        let index = list.iter().position(|item| Some(&item.note) != previous.as_ref()).unwrap_or(0);
        out.push(list.remove(index));
    }
    out
}

/// The plan as JSON, from the input as JSON: the interface of the site's
/// WebAssembly module. Errors come back as `{"error": "..."}`.
pub fn plan_json(input: &str) -> String {
    let result = serde_json::from_str::<Input>(input).map_err(|error| format!("input: {error}")).and_then(|input| plan(&input));
    match result {
        Ok(plan) => serde_json::to_string(&plan).unwrap_or_else(|error| error_json(&error.to_string())),
        Err(error) => error_json(&error),
    }
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests;
