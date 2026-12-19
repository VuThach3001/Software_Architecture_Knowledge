use super::*;

fn item(id: &str, unit: &str, note: &str, kind: Kind) -> Item {
    Item { id: id.into(), unit: unit.into(), note: note.into(), kind }
}

fn event(item: &str, at: &str, rating: u8) -> Event {
    Event { item: item.into(), at: at.into(), rating }
}

fn input(today: &str, items: Vec<Item>, units: Vec<Unit>, events: Vec<Event>) -> Input {
    Input { today: today.into(), items, units, events, config: Config::default() }
}

fn unit(code: &str, weight: f64, exam: Option<&str>) -> Unit {
    Unit { code: code.into(), weight, exam: exam.map(String::from) }
}

fn mcqs(unit: &str, notes: usize, per_note: usize) -> Vec<Item> {
    let mut out = Vec::new();
    for note in 0..notes {
        for index in 0..per_note {
            out.push(item(&format!("{unit}-q-{note}{index:02}"), unit, &format!("{unit}-n-{note}"), Kind::Mcq));
        }
    }
    out
}

#[test]
fn a_first_day_is_new_items_only_and_capped() {
    let plan = plan(&input("2026-12-13", mcqs("a", 5, 10), vec![], vec![])).unwrap();
    assert_eq!(plan.due, 0);
    assert_eq!(plan.new, 20, "at most 20 new items");
    assert_eq!(plan.unseen, 50);
    assert!(plan.items.iter().all(|item| item.reason == "new"));
    assert_eq!(plan.minutes, 20.0);
}

#[test]
fn replayed_events_give_the_fsrs_card() {
    let items = mcqs("a", 1, 1);
    let events = vec![event("a-q-000", "2026-12-01T08:00:00+07:00", 3), event("a-q-000", "2026-12-04T21:00:00+07:00", 3)];
    let (cards, notes) = cards(&items, &[], &events, date::parse("2026-12-13").unwrap(), &Config::default());
    assert!(notes.is_empty());
    let card = &cards["a-q-000"];
    let expected = fsrs::next(fsrs::first(3), 3, 3);
    assert_eq!(card.stability, expected.stability);
    assert_eq!(card.last, "2026-12-04");
    assert_eq!(card.due, date::format(date::parse("2026-12-04").unwrap() + fsrs::interval(expected.stability, 0.9)));
    assert_eq!((card.reviews, card.lapses), (2, 0));
}

#[test]
fn events_out_of_order_are_replayed_in_time_order() {
    let items = mcqs("a", 1, 1);
    let ordered = vec![event("a-q-000", "2026-12-01", 3), event("a-q-000", "2026-12-04", 1), event("a-q-000", "2026-12-05", 3)];
    let mut shuffled = ordered.clone();
    shuffled.rotate_left(1);
    let today = date::parse("2026-12-13").unwrap();
    let config = Config::default();
    assert_eq!(cards(&items, &[], &ordered, today, &config).0, cards(&items, &[], &shuffled, today, &config).0);
    assert_eq!(cards(&items, &[], &ordered, today, &config).0["a-q-000"].lapses, 1);
}

#[test]
fn due_reviews_come_first_and_the_backlog_is_capped() {
    let items = mcqs("a", 10, 10);
    // 100 cards reviewed long ago: all due after a missed month.
    let events: Vec<Event> = items.iter().map(|item| event(&item.id, "2026-10-01", 3)).collect();
    let plan = plan(&input("2026-12-13", items, vec![], events)).unwrap();
    assert_eq!(plan.due, 100);
    assert_eq!(plan.items.len(), 35, "35 minutes of one-minute items");
    assert_eq!(plan.backlog, 65);
    assert_eq!(plan.new, 0, "no new items while reviews fill the day");
    assert!(plan.items.iter().all(|item| item.reason == "review"));
}

#[test]
fn reviews_then_new_items_in_the_time_left() {
    let items = mcqs("a", 2, 10);
    let events = vec![event("a-q-000", "2026-12-01", 3), event("a-q-100", "2026-12-12", 3)];
    let plan = plan(&input("2026-12-13", items, vec![], events)).unwrap();
    assert_eq!(plan.due, 1, "only the card from Dec 1 is due");
    assert_eq!(plan.items[0].id, "a-q-000");
    assert_eq!(plan.items[0].reason, "review");
    assert!(plan.items[0].retrievability.unwrap() < 0.9);
    assert_eq!(plan.new, 18, "the other 18 unseen items fit");
    assert_eq!(plan.forecast[0], 1);
}

#[test]
fn one_written_answer_a_day() {
    let mut items = mcqs("a", 1, 3);
    for index in 0..3 {
        items.push(item(&format!("a-w-{index}"), "a", "a-n-9", Kind::Written));
    }
    let plan = plan(&input("2026-12-13", items, vec![], vec![])).unwrap();
    assert_eq!(plan.items.iter().filter(|item| item.kind == Kind::Written).count(), 1);
    assert_eq!(plan.minutes, 18.0, "three MCQs and one written answer");
}

#[test]
fn new_items_are_shared_by_weight_and_exam_soon() {
    let mut items = mcqs("far", 5, 10);
    items.extend(mcqs("soon", 5, 10));
    let units = vec![unit("far", 1.0, None), unit("soon", 1.0, Some("2026-12-20"))];
    let plan = plan(&input("2026-12-13", items.clone(), units, vec![])).unwrap();
    let soon = plan.items.iter().filter(|item| item.unit == "soon").count();
    // Exam in 7 of 21 days: weight 1 + 2 * 14/21 = 2.33, so about 70% of 20.
    assert_eq!(plan.new, 20);
    assert!((13..=15).contains(&soon), "{soon} of 20 for the course with an exam soon");

    let units = vec![unit("far", 3.0, None), unit("soon", 1.0, None)];
    let plan = super::plan(&input("2026-12-13", items, units, vec![])).unwrap();
    assert_eq!(plan.items.iter().filter(|item| item.unit == "far").count(), 15, "weights 3:1");
}

#[test]
fn no_interval_runs_past_the_exam() {
    let items = mcqs("a", 1, 1);
    let events = vec![event("a-q-000", "2026-12-10", 4), event("a-q-000", "2026-12-14", 4)];
    let units = vec![unit("a", 1.0, Some("2026-12-20"))];
    let (cards, _) = cards(&items, &units, &events, date::parse("2026-12-13").unwrap(), &Config::default());
    assert_eq!(cards["a-q-000"].due, "2026-12-19", "the day before the exam");
    let plan = plan(&input("2026-12-15", items, units, vec![])).unwrap();
    assert!(plan.items[0].next.iter().all(|&days| days <= 4), "{:?}", plan.items[0].next);
}

#[test]
fn interleaving_separates_notes() {
    let items = vec![
        item("x1", "a", "n1", Kind::Mcq),
        item("x2", "a", "n1", Kind::Mcq),
        item("x3", "a", "n1", Kind::Mcq),
        item("y1", "a", "n2", Kind::Mcq),
        item("y2", "a", "n2", Kind::Mcq),
    ];
    let plan = plan(&input("2026-12-13", items, vec![], vec![])).unwrap();
    let notes: Vec<&str> = plan.items.iter().map(|item| item.note.as_str()).collect();
    assert_eq!(notes, ["n1", "n2", "n1", "n2", "n1"]);
}

#[test]
fn bad_input_is_reported_not_fatal() {
    let items = mcqs("a", 1, 2);
    let events = vec![event("gone", "2026-12-01", 3), event("a-q-000", "yesterday", 3), event("a-q-001", "2026-12-01", 7)];
    let plan = plan(&input("2026-12-13", items, vec![], events)).unwrap();
    assert_eq!(plan.notes.len(), 3, "{:?}", plan.notes);
    assert_eq!(plan.new, 2);
    assert!(plan_json("{").contains("\"error\""));
    assert!(plan_json(r#"{"today":"13/12/2026","items":[]}"#).contains("today is not a date"));
    let json = plan_json(r#"{"today":"2026-12-13","items":[{"id":"a","unit":"u","note":"n","type":"mcq"}]}"#);
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["items"][0]["id"], "a");
    assert_eq!(value["items"][0]["next"].as_array().unwrap().len(), 4);
}

/// test/expected.json is the plan for test/input.json; CI checks that the
/// WebAssembly build gives the same (test/wasm.mjs). With KB_UPDATE_GOLDEN
/// set, the file is written instead.
#[test]
fn the_plan_matches_the_golden_file() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test");
    let input = std::fs::read_to_string(dir.join("input.json")).unwrap();
    let actual: serde_json::Value = serde_json::from_str(&plan_json(&input)).unwrap();
    let path = dir.join("expected.json");
    if std::env::var_os("KB_UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&actual).unwrap() + "\n").unwrap();
    }
    let expected: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(actual, expected);
    assert!(actual["error"].is_null(), "{actual}");
}

#[test]
fn what_was_practised_today_counts_against_the_day() {
    let mut items = mcqs("a", 5, 10);
    items.push(item("a-w-0", "a", "a-n-9", Kind::Written));
    items.push(item("a-w-1", "a", "a-n-9", Kind::Written));
    // Earlier today: 12 new MCQs (one of them twice) and one written answer.
    let mut events: Vec<Event> = items[..12].iter().map(|item| event(&item.id, "2026-12-13T07:00:00+07:00", 3)).collect();
    events.push(event(&items[0].id, "2026-12-13T07:30:00+07:00", 1));
    events.push(event("a-w-0", "2026-12-13T07:40:00+07:00", 3));
    let plan = plan(&input("2026-12-13", items, vec![], events)).unwrap();
    assert_eq!((plan.done, plan.done_minutes), (13, 27.0));
    assert_eq!(plan.due, 0, "items practised today are not due again today");
    assert_eq!(plan.new, 7, "20 new a day, 13 already seen (12 MCQs and the written one)");
    assert!(plan.items.iter().all(|item| item.kind == Kind::Mcq), "the written answer of the day is done");
    assert_eq!(plan.minutes, 7.0, "35 minutes, 27 used, 7 new MCQs planned");
}

#[test]
fn again_on_first_sight_is_not_a_lapse() {
    let items = mcqs("a", 1, 1);
    let events = vec![event("a-q-000", "2026-12-01", 1), event("a-q-000", "2026-12-02", 3), event("a-q-000", "2026-12-05", 1)];
    let (cards, _) = cards(&items, &[], &events, date::parse("2026-12-13").unwrap(), &Config::default());
    assert_eq!((cards["a-q-000"].lapses, cards["a-q-000"].first.as_str()), (1, "2026-12-01"));
}

#[test]
fn a_flashcard_takes_half_a_minute() {
    let items: Vec<Item> = (0..4).map(|index| item(&format!("glossary-t{index}"), "glossary", "glossary", Kind::Card)).collect();
    let plan = plan(&input("2026-12-13", items, vec![], vec![])).unwrap();
    assert_eq!(plan.new, 4);
    assert_eq!(plan.minutes, 2.0, "four cards of half a minute");
    let json: serde_json::Value = serde_json::from_str(r#"{ "id": "x", "unit": "u", "note": "n", "type": "card" }"#).unwrap();
    assert_eq!(serde_json::from_value::<Item>(json).unwrap().kind, Kind::Card);
}
