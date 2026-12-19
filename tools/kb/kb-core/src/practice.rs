//! What practice needs from the repo, for the scheduler (`kb today`) and the
//! site's Today page: the reviewed items in note order, and the units they
//! are shared between. A unit is a topic (its id); the glossary is a unit of
//! its own, `glossary`, with one flashcard per term. Only `reviewed` items
//! of the notes are practised; glossary terms are written by hand and are
//! always practised.

use kb_sched::{Event, Item, Kind, Unit as PlanUnit};

use crate::check::{GLOSSARY_UNIT, glossary_id};
use crate::model::{ItemStatus, ItemType};
use crate::repo::Repo;

/// The note of the glossary cards.
pub const GLOSSARY_NOTE: &str = "glossary";

pub fn kind(kind: ItemType) -> Kind {
    match kind {
        ItemType::Mcq => Kind::Mcq,
        ItemType::Numeric => Kind::Numeric,
        ItemType::Written => Kind::Written,
        ItemType::Code => Kind::Code,
        ItemType::Card => Kind::Card,
    }
}

/// The reviewed items: topics in roadmap order, practice files by name,
/// items as written; then the glossary cards in glossary order.
pub fn items(repo: &Repo) -> Vec<Item> {
    let mut out = Vec::new();
    for topic in &repo.topics {
        for file in topic.practice.iter().filter_map(|doc| doc.doc.as_ref()) {
            for item in file.items.iter().filter(|item| item.status == ItemStatus::Reviewed) {
                out.push(Item { id: item.id.clone(), unit: topic.meta.id.clone(), note: file.note.clone(), kind: kind(item.kind) });
            }
        }
    }
    for term in repo.glossary.iter().flat_map(|glossary| &glossary.terms) {
        out.push(Item { id: glossary_id(&term.abbr), unit: GLOSSARY_UNIT.into(), note: GLOSSARY_NOTE.into(), kind: Kind::Card });
    }
    out
}

/// The units that have items, each with weight 1 and no exam: the site
/// keeps weights and exam dates per device.
pub fn units(items: &[Item]) -> Vec<PlanUnit> {
    let mut codes: Vec<&str> = Vec::new();
    for item in items {
        if !codes.contains(&item.unit.as_str()) {
            codes.push(&item.unit);
        }
    }
    codes.into_iter().map(|code| PlanUnit { code: code.to_string(), weight: 1.0, exam: None }).collect()
}

/// Review events from a progress file the site exported: either a list of
/// events or an object with an `events` list.
pub fn read_events(text: &str) -> Result<Vec<Event>, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("not JSON: {error}"))?;
    let list = match value {
        serde_json::Value::Array(_) => value,
        serde_json::Value::Object(mut object) => object.remove("events").ok_or("no \"events\" list in it")?,
        _ => return Err("neither a list of events nor an object with one".into()),
    };
    serde_json::from_value(list).map_err(|error| format!("events: {error}"))
}

/// Hours east of UTC for "today": Vietnam, UTC+7, no daylight saving.
pub const UTC_OFFSET_HOURS: i64 = 7;

/// Today's date at UTC+7, "YYYY-MM-DD".
pub fn today() -> String {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs()) as i64;
    civil_date(seconds + UTC_OFFSET_HOURS * 3600)
}

/// The date of a count of seconds since 1970-01-01, "YYYY-MM-DD" (Howard
/// Hinnant's algorithm).
pub fn civil_date(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
