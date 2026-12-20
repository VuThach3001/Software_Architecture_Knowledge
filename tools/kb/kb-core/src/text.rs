//! Text helpers: Unicode form, accent-free matching, code and math
//! stripping, counts, ids and the secret patterns.

use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::{UnicodeNormalization, is_nfc};

/// True when the text is in Unicode NFC, as every file must be.
pub fn is_nfc_text(text: &str) -> bool {
    is_nfc(text)
}

/// Lower case without accents, runs of white space as one space, for
/// matching phrases and names.
pub fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| match c {
            'đ' | 'Đ' => 'd',
            other => other,
        })
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// An id part from a name: lower case, every run of other characters one
/// `-` ("07_NeoOs" → "07-neoos", "After-run" → "after-run", "I²C" → "i-c").
pub fn kebab(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

static DISPLAY_MATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\$\$.*?\$\$").unwrap());
static INLINE_MATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$[^$\n]*\$").unwrap());

/// The text with `$$…$$` and `$…$` math blanked out. An escaped `\$` is a
/// dollar sign, not math. Line breaks are kept, so line numbers still hold.
pub fn strip_math(text: &str) -> String {
    let blank = |caps: &regex::Captures| -> String {
        let breaks: String = caps[0].chars().filter(|c| *c == '\n').collect();
        format!(" {breaks}")
    };
    let unescaped = text.replace("\\$", "  ");
    let without_display = DISPLAY_MATH.replace_all(&unescaped, blank);
    INLINE_MATH.replace_all(&without_display, blank).into_owned()
}

/// A fenced code block: the line its opening fence is on (from 1), how
/// many lines it holds between its fences, and whether it is a Mermaid
/// diagram (```` ```mermaid ````).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fence {
    pub line: usize,
    pub lines: usize,
    pub mermaid: bool,
}

/// True when an opening fence line is that of a Mermaid diagram.
pub fn is_mermaid_fence(raw: &str) -> bool {
    let info = raw.trim_start().trim_start_matches(['`', '~']).trim();
    info.split_whitespace().next().is_some_and(|lang| lang.eq_ignore_ascii_case("mermaid"))
}

/// One line of Markdown, as far as fences and headings go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line<'a> {
    /// A fence, or a line inside a fenced block.
    Code,
    /// `level` 1 to 6 and the heading's text, closing `#`s removed.
    Heading(usize, &'a str),
    Text(&'a str),
}

/// The lines of a Markdown text, telling code, headings and text apart.
pub fn markdown_lines(text: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    scan(text, |raw, fence| {
        out.push(match fence {
            Some(_) => Line::Code,
            None => heading(raw).map_or(Line::Text(raw), |(level, title)| Line::Heading(level, title)),
        })
    });
    out
}

/// A level and a title when the line is an ATX heading.
fn heading(raw: &str) -> Option<(usize, &str)> {
    let indent = raw.len() - raw.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let line = &raw[indent..];
    let hashes = line.chars().take_while(|c| *c == '#').count();
    let rest = &line[hashes..];
    ((1..=6).contains(&hashes) && (rest.is_empty() || rest.starts_with([' ', '\t'])))
        .then(|| (hashes, rest.trim().trim_end_matches('#').trim()))
}

/// Where a line stands in fenced code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FenceLine {
    Open,
    Inside,
    Close,
}

/// Calls `each` with every line and where it stands in fenced code. Up to
/// three spaces of indent still make a fence; a block is closed by a fence
/// of the same character, at least as long, with nothing after it.
fn scan<'a>(text: &'a str, mut each: impl FnMut(&'a str, Option<FenceLine>)) {
    let mut open: Option<(char, usize)> = None;
    for raw in text.lines() {
        let indent = raw.len() - raw.trim_start_matches(' ').len();
        let line = if indent <= 3 { &raw[indent..] } else { "" };
        let marker = line.chars().next().filter(|c| *c == '`' || *c == '~');
        let run = marker.map_or(0, |c| line.chars().take_while(|x| *x == c).count());
        let state = match (open, marker) {
            (None, Some(c)) if run >= 3 => {
                open = Some((c, run));
                Some(FenceLine::Open)
            }
            (Some((c, length)), Some(m)) if m == c && run >= length && line[run..].trim().is_empty() => {
                open = None;
                Some(FenceLine::Close)
            }
            (Some(_), _) => Some(FenceLine::Inside),
            (None, _) => None,
        };
        each(raw, state);
    }
}

/// The fenced code blocks of a Markdown text. A block left open runs to the end.
pub fn fences(text: &str) -> Vec<Fence> {
    let mut out = Vec::new();
    let mut open: Option<Fence> = None;
    let mut number = 0;
    scan(text, |raw, state| {
        number += 1;
        match state {
            Some(FenceLine::Open) => open = Some(Fence { line: number, lines: 0, mermaid: is_mermaid_fence(raw) }),
            Some(FenceLine::Inside) => {
                if let Some(fence) = open.as_mut() {
                    fence.lines += 1;
                }
            }
            Some(FenceLine::Close) => out.extend(open.take()),
            None => {}
        }
    });
    out.extend(open);
    out
}

/// The text without its fenced code blocks (each code line left empty).
pub fn strip_code(text: &str) -> String {
    let kinds = markdown_lines(text);
    text.lines().zip(kinds).map(|(raw, kind)| if kind == Line::Code { "" } else { raw }).collect::<Vec<_>>().join("\n")
}

/// Words outside code and math: whitespace-separated tokens with a letter or digit.
pub fn word_count(text: &str) -> usize {
    strip_math(&strip_code(text)).split_whitespace().filter(|word| word.chars().any(char::is_alphanumeric)).count()
}

static LATEX_COMMAND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[A-Za-z]+").unwrap());

/// Length in characters, with LaTeX commands and the `$ { } \` around them removed.
pub fn visible_len(text: &str) -> usize {
    let without_commands = LATEX_COMMAND.replace_all(text, "");
    let kept: String = without_commands.chars().filter(|c| !matches!(c, '$' | '{' | '}' | '\\')).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ").chars().count()
}

/// For each name, the numbers of the lines that contain it as whole words
/// (as `contains_words` finds them): `(index of the name, line)`, by name,
/// then line. Every line and every name is folded only once, so a long list
/// of names stays fast.
pub fn names_in_lines(text: &str, names: &[&str]) -> Vec<(usize, usize)> {
    let names: Vec<(usize, String)> =
        names.iter().enumerate().map(|(index, name)| (index, word_text(name))).filter(|(_, name)| !name.is_empty()).collect();
    let mut found = Vec::new();
    for (line_index, line) in text.lines().enumerate() {
        let line = word_text(line);
        for (name_index, name) in &names {
            if contains_folded(&line, name) {
                found.push((*name_index, line_index + 1));
            }
        }
    }
    found.sort_unstable();
    found
}

/// A text made ready for whole-word matching: `_` read as a space, then
/// folded. Match many names against it with `contains_folded`.
pub fn word_text(text: &str) -> String {
    fold(&text.replace('_', " "))
}

/// `contains_words` for a haystack and a needle both made with `word_text`.
pub fn contains_folded(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let boundary = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    haystack
        .match_indices(needle)
        .any(|(at, _)| boundary(haystack[..at].chars().next_back()) && boundary(haystack[at + needle.len()..].chars().next()))
}

/// True when `needle` occurs in `haystack` as whole words, accents and case
/// ignored. `_` separates words like a space, so `Foo_Name` contains `Name`
/// and `First_Last` contains `First Last`.
pub fn contains_words(haystack: &str, needle: &str) -> bool {
    contains_folded(&word_text(haystack), &word_text(needle))
}

/// Patterns of secrets that must never be committed, with what they are.
static SECRETS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
        ("a JSON Web Token", r"eyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}"),
        ("a GitHub token", r"\b(gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,})\b"),
        ("a private key", r"-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY( BLOCK)?-----"),
        ("an AWS access key", r"\b(AKIA|ASIA)[0-9A-Z]{16}\b"),
        ("a Slack token", r"\bxox[abposr]-[A-Za-z0-9-]{10,}\b"),
        ("a Google API key", r"\bAIza[0-9A-Za-z_-]{35}\b"),
    ]
    .into_iter()
    .map(|(what, pattern)| (what, Regex::new(pattern).unwrap()))
    .collect()
});

/// Secrets in the text: the line and what the match looks like.
pub fn secrets(text: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for (what, pattern) in SECRETS.iter() {
            if pattern.is_match(line) {
                found.push((index + 1, *what));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_and_matching() {
        assert_eq!(fold("  All of  the ABOVE "), "all of the above");
        assert!(contains_words("Answer: all of the above.", "All of the above"));
        assert!(contains_words("pkg SwS_Secret_Cust", "secret"), "an underscore separates words");
        assert!(contains_words("C:/Users/First_Last/x", "First Last"), "a name with a space, written with an underscore");
        assert!(!contains_words("Secretary", "secret"), "whole words only");
    }

    #[test]
    fn names_in_lines_finds_what_contains_words_finds() {
        let text = "Foo_Name here\nnothing\nthe  SECRET, and Name\n_name_ again\nSecretary";
        let names = ["name", "secret", "First Last", "", "_"];
        let mut expected = Vec::new();
        for (index, name) in names.iter().enumerate() {
            for (line_index, line) in text.lines().enumerate() {
                if contains_words(line, name) {
                    expected.push((index, line_index + 1));
                }
            }
        }
        assert_eq!(names_in_lines(text, &names), expected);
        assert_eq!(expected, [(0, 1), (0, 3), (0, 4), (1, 3)]);
    }

    #[test]
    fn kebab_ids() {
        assert_eq!(kebab("07_NeoOs"), "07-neoos");
        assert_eq!(kebab("01_compile_pipeline"), "01-compile-pipeline");
        assert_eq!(kebab("After-run"), "after-run");
        assert_eq!(kebab("I/O (HW)"), "i-o-hw");
        assert_eq!(kebab("A2L"), "a2l");
    }

    #[test]
    fn markdown_structure() {
        let text = "# T\n\n```c\n# not a heading\n```\n#### 1. Essence ##\n#hashtag\n";
        let lines = markdown_lines(text);
        assert_eq!(lines[0], Line::Heading(1, "T"));
        assert_eq!(lines[2], Line::Code);
        assert_eq!(lines[3], Line::Code);
        assert_eq!(lines[4], Line::Code);
        assert_eq!(lines[5], Line::Heading(4, "1. Essence"));
        assert_eq!(lines[6], Line::Text("#hashtag"));
        assert_eq!(fences(text), [Fence { line: 3, lines: 1, mermaid: false }]);
        assert_eq!(fences("a\n~~~\nx\ny\n"), [Fence { line: 2, lines: 2, mermaid: false }], "an open block runs to the end");
        assert_eq!(
            fences("```\n```\n```\nz\n```\n"),
            [Fence { line: 1, lines: 0, mermaid: false }, Fence { line: 3, lines: 1, mermaid: false }]
        );
        assert_eq!(fences("``` Mermaid\nflowchart LR\n```\n"), [Fence { line: 1, lines: 1, mermaid: true }]);
        assert!(is_mermaid_fence("  ~~~mermaid title") && !is_mermaid_fence("```mermaidx") && !is_mermaid_fence("```c"));
    }

    #[test]
    fn words_math_and_code() {
        assert_eq!(word_count("Voltage $V_d = 0.9 V_s$ and $$\\int x\\,dx$$ drops."), 3);
        assert_eq!(word_count("One two\n```\nint x = 1;\n```\nthree"), 3);
        assert_eq!(visible_len("$\\cos\\alpha$ drops"), 5);
        assert_eq!(strip_math("a $x\ny$ b $$\nz\n$$ c").matches('\n').count(), 3, "every line break is kept");
    }

    #[test]
    fn secret_patterns() {
        let token = format!("ghp_{}", "a1B2".repeat(9));
        assert_eq!(secrets(&format!("x\nkey = \"{token}\"\n")), [(2, "a GitHub token")]);
        let key = format!("-----BEGIN OPENSSH {}-----", "PRIVATE KEY");
        assert_eq!(secrets(&key), [(1, "a private key")]);
        let jwt = format!("eyJ{}.eyJ{}.{}", "a".repeat(12), "b".repeat(12), "c".repeat(12));
        assert_eq!(secrets(&jwt), [(1, "a JSON Web Token")]);
        assert!(secrets("ghp_short and AKIA in prose").is_empty());
    }
}
