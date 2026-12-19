//! `kb stats`: how much content each topic has.

use std::collections::BTreeMap;

use crate::model::{ItemStatus, ItemType, NoteStatus};
use crate::repo::Repo;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TopicStats {
    pub id: String,
    pub path: String,
    /// Notes planned in roadmap.toml that have no file yet.
    pub planned: usize,
    pub notes: BTreeMap<NoteStatus, usize>,
    pub items: BTreeMap<ItemStatus, usize>,
    /// Reviewed items by type: what practice can use.
    pub reviewed_by_type: BTreeMap<ItemType, usize>,
}

/// Every topic with a note, an item or a planned note.
pub fn stats(repo: &Repo) -> Vec<TopicStats> {
    repo.topics
        .iter()
        .map(|topic| {
            let mut stats = TopicStats { id: topic.meta.id.clone(), path: topic.meta.path.clone(), ..Default::default() };
            stats.planned = topic.meta.planned.iter().filter(|stem| topic.note(stem).is_none()).count();
            for meta in topic.notes.iter().filter_map(|note| note.meta.as_ref()) {
                *stats.notes.entry(meta.status).or_default() += 1;
            }
            for item in topic.practice.iter().filter_map(|doc| doc.doc.as_ref()).flat_map(|doc| &doc.items) {
                *stats.items.entry(item.status).or_default() += 1;
                if item.status == ItemStatus::Reviewed {
                    *stats.reviewed_by_type.entry(item.kind).or_default() += 1;
                }
            }
            stats
        })
        .filter(|stats| stats.planned > 0 || !stats.notes.is_empty() || !stats.items.is_empty())
        .collect()
}

fn count<K: Ord>(map: &BTreeMap<K, usize>, key: K) -> usize {
    map.get(&key).copied().unwrap_or(0)
}

/// A Markdown table, a total row, and the glossary's cards.
pub fn to_markdown(all: &[TopicStats], glossary_terms: usize) -> String {
    let mut out = String::from("| Topic | Planned | Notes reviewed | Notes draft | Items reviewed | Items draft | Items flagged |");
    for kind in ItemType::ALL {
        out.push_str(&format!(" {} |", kind.name()));
    }
    out.push_str("\n| --- | ---: | ---: | ---: | ---: | ---: | ---: |");
    out.push_str(&" ---: |".repeat(ItemType::ALL.len()));
    out.push('\n');
    let mut total = TopicStats { id: "**total**".into(), ..Default::default() };
    for topic in all {
        total.planned += topic.planned;
        for (status, n) in &topic.notes {
            *total.notes.entry(*status).or_default() += n;
        }
        for (status, n) in &topic.items {
            *total.items.entry(*status).or_default() += n;
        }
        for (kind, n) in &topic.reviewed_by_type {
            *total.reviewed_by_type.entry(*kind).or_default() += n;
        }
    }
    for topic in all.iter().chain([&total]) {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            topic.id,
            topic.planned,
            count(&topic.notes, NoteStatus::Reviewed),
            count(&topic.notes, NoteStatus::Draft),
            count(&topic.items, ItemStatus::Reviewed),
            count(&topic.items, ItemStatus::Draft),
            count(&topic.items, ItemStatus::Flagged),
        ));
        for kind in ItemType::ALL {
            out.push_str(&format!(" {} |", count(&topic.reviewed_by_type, kind)));
        }
        out.push('\n');
    }
    out.push_str(&format!("\nGlossary: {glossary_terms} terms, each also a flashcard.\n"));
    out
}
