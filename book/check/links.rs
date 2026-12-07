//! Every link in the book leads somewhere: a chapter, a heading in it, or
//! an image. Links to other sites are left alone.
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn read(file: &str) -> String {
    fs::read_to_string(src().join(file)).unwrap_or_else(|e| panic!("cannot read {file}: {e}"))
}

/// The lines of a chapter that are prose, not code: fenced blocks are
/// skipped, so a `#` hidden line or a `[..](..)` in code is not taken for
/// a heading or a link.
fn prose(text: &str) -> Vec<&str> {
    let mut in_code = false;
    text.lines()
        .filter(|line| {
            if line.trim_start().starts_with("```") {
                in_code = !in_code;
                return false;
            }
            !in_code
        })
        .collect()
}

/// The `id` mdBook gives a heading: lower case, spaces become `-`, and
/// anything but letters, digits, `-` and `_` is dropped.
fn heading_id(heading: &str) -> String {
    heading
        .chars()
        .filter_map(|ch| {
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                Some(ch.to_ascii_lowercase())
            } else if ch.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

fn heading_ids(text: &str) -> HashSet<String> {
    prose(text)
        .into_iter()
        .filter_map(|line| {
            let title = line.trim_start_matches('#');
            (title.len() < line.len() && title.starts_with(' ')).then(|| heading_id(title.trim()))
        })
        .collect()
}

/// The targets of `[text](target)` and `![alt](target)` links.
fn link_targets(text: &str) -> Vec<String> {
    let mut targets = Vec::new();
    for line in prose(text) {
        let mut rest = line;
        while let Some(start) = rest.find("](") {
            rest = &rest[start + 2..];
            if let Some(end) = rest.find(')') {
                targets.push(rest[..end].to_string());
                rest = &rest[end..];
            }
        }
    }
    targets
}

#[test]
fn every_link_leads_somewhere() {
    let mut broken = Vec::new();
    let mut chapters: Vec<&str> = super::CHAPTERS.to_vec();
    chapters.push("SUMMARY.md");
    for chapter in chapters {
        let text = read(chapter);
        for target in link_targets(&text) {
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let (path, anchor) = match target.split_once('#') {
                Some((path, anchor)) => (path, Some(anchor)),
                None => (target.as_str(), None),
            };
            let file = if path.is_empty() { chapter } else { path };
            if !src().join(file).is_file() {
                broken.push(format!("{chapter}: {target} (no such file)"));
                continue;
            }
            if let Some(anchor) = anchor {
                if !heading_ids(&read(file)).contains(anchor) {
                    broken.push(format!("{chapter}: {target} (no such heading)"));
                }
            }
        }
    }
    assert!(broken.is_empty(), "broken links:\n{}", broken.join("\n"));
}

/// Every chapter in `SUMMARY.md` is compiled by the doc tests, and every
/// chapter compiled is in the book.
#[test]
fn every_chapter_is_checked() {
    let in_summary: Vec<String> = link_targets(&read("SUMMARY.md"));
    let checked: Vec<String> = super::CHAPTERS.iter().map(|c| c.to_string()).collect();
    assert_eq!(
        in_summary, checked,
        "lib.rs and SUMMARY.md list different chapters"
    );
}

#[test]
fn heading_ids_follow_mdbook() {
    assert_eq!(
        heading_id("Filling a container with a `with` block"),
        "filling-a-container-with-a-with-block"
    );
    assert_eq!(heading_id("Showing and hiding"), "showing-and-hiding");
}
