//! `kb index`: the topic index of the root README, between its markers,
//! from roadmap.toml. An area is a `##` section; its groups and topics are
//! `###` headings with their children listed below them, nested groups in
//! bold, and a topic nested in a topic indented under it.

use crate::model::{RoadmapFile, Topic};
use crate::repo::parent_of;

pub const START: &str = "<!-- index:start (generated: kb index) -->";
pub const END: &str = "<!-- index:end -->";

/// A child of a folder: a group folder or a topic.
enum Entry<'a> {
    Folder(&'a str, &'a str),
    Topic(&'a Topic),
}

impl Entry<'_> {
    fn path(&self) -> &str {
        match self {
            Entry::Folder(path, _) => *path,
            Entry::Topic(topic) => topic.path.as_str(),
        }
    }
}

fn children<'a>(roadmap: &'a RoadmapFile, parent: &str) -> Vec<Entry<'a>> {
    let mut out: Vec<Entry> = roadmap
        .folders
        .iter()
        .filter(|folder| parent_of(&folder.path) == parent)
        .map(|folder| Entry::Folder(&folder.path, &folder.title))
        .chain(roadmap.topics.iter().filter(|topic| parent_of(&topic.path) == parent).map(Entry::Topic))
        .collect();
    out.sort_by(|a, b| a.path().cmp(b.path()));
    out
}

/// The marks before a topic: priority, 🔗 when linked, ✚ when added.
pub fn marks(topic: &Topic) -> String {
    let mut marks = topic.priority.mark().to_string();
    if topic.link {
        marks.push_str(" 🔗");
    }
    if topic.added {
        marks.push_str(" ✚");
    }
    marks
}

fn list(roadmap: &RoadmapFile, parent: &str, depth: usize, lines: &mut Vec<String>) {
    let indent = "  ".repeat(depth);
    for entry in children(roadmap, parent) {
        match entry {
            Entry::Topic(topic) => {
                lines.push(format!("{indent}- {} [{}]({}/)", marks(topic), topic.title, topic.path));
                list(roadmap, &topic.path, depth + 1, lines);
            }
            Entry::Folder(path, title) => {
                lines.push(format!("{indent}- **[{title}]({path}/)**"));
                list(roadmap, path, depth + 1, lines);
            }
        }
    }
}

/// The lines between the markers.
pub fn render(roadmap: &RoadmapFile) -> Vec<String> {
    let mut lines = Vec::new();
    for entry in children(roadmap, "") {
        let Entry::Folder(area, title) = entry else { continue };
        let number = area.get(..2).unwrap_or(area);
        lines.extend([String::new(), "---".into(), String::new(), format!("## {number} — {title}"), String::new()]);
        for child in children(roadmap, area) {
            match child {
                Entry::Topic(topic) => {
                    lines.push(format!("### {} [{}]({}/)", marks(topic), topic.title, topic.path));
                    list(roadmap, &topic.path, 0, &mut lines);
                }
                Entry::Folder(path, title) => {
                    lines.push(format!("### [{title}]({path}/)"));
                    list(roadmap, path, 0, &mut lines);
                }
            }
            lines.push(String::new());
        }
    }
    lines
}

/// The README with its index rewritten (line ends as `\n`); an error when
/// the markers are missing or out of order.
pub fn update(readme: &str, roadmap: &RoadmapFile) -> Result<String, String> {
    let text = readme.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let start = lines.iter().position(|line| line.trim() == START);
    let end = lines.iter().position(|line| line.trim() == END);
    let (Some(start), Some(end)) = (start, end) else {
        return Err(format!("the README has no topic index: put the lines {START} and {END} where kb index should write it"));
    };
    if end < start {
        return Err(format!("{END} comes before {START} in the README"));
    }
    let mut out: Vec<String> = lines[..=start].iter().map(|line| line.to_string()).collect();
    out.extend(render(roadmap));
    out.extend(lines[end..].iter().map(|line| line.to_string()));
    Ok(out.join("\n"))
}
