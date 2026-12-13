//! `compile_glob`: split a workspace glob into folder segments.

use regex::Regex;
use std::sync::LazyLock;

use super::glob_step::GlobSegment;

/// A regex no folder name matches, for a segment whose pattern does not compile.
static NEVER: LazyLock<Regex> = LazyLock::new(|| Regex::new("^$never").expect("static pattern"));

/// The regex of one folder-name pattern: regex specials escaped, `*` as `[^/]*`, `?` as `[^/]`, `{a,b}` as a choice.
/// Compiled once per wildcard segment, each time `compile_glob` builds a glob's segments.
fn segment_regex(text: &str) -> Option<Regex> {
    let mut source = String::from("^");
    let mut braces = Vec::new();
    for ch in text.chars() {
        match ch {
            '.' | '+' | '^' | '$' | '(' | ')' | '|' | '[' | ']' | '\\' => {
                source.push('\\');
                source.push(ch);
            }
            '*' if source.ends_with("[^/]*") => {}
            '*' => source.push_str("[^/]*"),
            '?' => source.push_str("[^/]"),
            '{' => {
                braces.push(source.len());
                source.push_str("(?:");
            }
            ',' if !braces.is_empty() => source.push('|'),
            '}' if !braces.is_empty() => {
                braces.pop();
                source.push(')');
            }
            other => source.push(other),
        }
    }
    source.push('$');
    Regex::new(&source).ok()
}

/// A glob's folder segments: `*`, `?` and `{a,b}` within one, `**` across them. Empty and `.` segments are dropped.
/// A pattern that is not a valid regex matches no folder.
pub(super) fn compile_glob(pattern: &str) -> Vec<GlobSegment> {
    pattern
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .map(|text| {
            let text = text.to_string();
            if text == "**" {
                return GlobSegment {
                    text,
                    globstar: true,
                    wildcard: true,
                    re: None,
                };
            }
            if !text.contains(['*', '?', '{']) {
                return GlobSegment {
                    text,
                    globstar: false,
                    wildcard: false,
                    re: None,
                };
            }
            let re = segment_regex(&text).unwrap_or_else(|| NEVER.clone());
            GlobSegment {
                text,
                globstar: false,
                wildcard: true,
                re: Some(re),
            }
        })
        .collect()
}
