//! `has_mark`: whether a declaration carries the test or entry attribute (fork orphans.ts `hasMark`,
//! `testAttributeFor`, and the attribute patterns of the line-walk fallback).

use tool_orphans_graph::file_lines;
use tool_orphans_graph::file_parse;
use super::has_attribute;
use tool_orphans_graph::RunState;
use regex::Regex;
use std::sync::LazyLock;

/// Rust's test attributes for the line walk: `#[test]`, any path ending in `test` (`#[tokio::test]`), `#[rstest]`.
/// The trailing class is the fork's ASCII `\b` after a word character.
pub(super) static RUST_TEST_ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| attribute(r"#\[\s*(?:[A-Za-z_][A-Za-z0-9_]*::)*test(?:[^A-Za-z0-9_]|$)|#\[\s*rstest(?:[^A-Za-z0-9_]|$)"));
/// Swift Testing's `@Test`, for the line walk.
pub(super) static SWIFT_TEST_ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| attribute(r"@Test(?:[^A-Za-z0-9_]|$)"));
/// Swift's `@main`, for the line walk; the boundary keeps `@mainActor`-style names out.
pub(super) static MAIN_ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| attribute(r"@main(?:[^A-Za-z0-9_]|$)"));

fn attribute(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|err| panic!("invalid attribute pattern: {err}"))
}

/// Whether the declaration at `site`, in a file of `language`, carries the entry attribute (`main`: Swift's `@main`)
/// or a test attribute (Rust `#[test]` and kin, Swift `@Test`). Read from the file's parse by position and name; the
/// line walk only when the file has no parse. Any other language has no such attribute.
pub(super) fn has_mark(st: &mut RunState<'_>, site: &MarkSite<'_>, language: &str, main: bool) -> bool {
    if let Some(parse) = file_parse(st, language, site.path) {
        let Some(row) = site.start_line.checked_sub(1) else {
            return false;
        };
        return parse.decls_at(row, site.start_column, site.name).iter().any(|d| if main { d.main } else { d.test });
    }
    let attr: &Regex = match (language, main) {
        ("swift", true) => &MAIN_ATTRIBUTE,
        ("rust", false) => &RUST_TEST_ATTRIBUTE,
        ("swift", false) => &SWIFT_TEST_ATTRIBUTE,
        _ => return false,
    };
    let Some(lines) = file_lines(st, site.path) else {
        return false;
    };
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    has_attribute(&lines, site.start_line, Some(attr))
}

/// A declaration's position and name, as the attribute rules look it up.
pub(super) struct MarkSite<'s> {
    /// The declaration's name.
    pub(super) name: &'s str,
    /// Its file.
    pub(super) path: &'s str,
    /// Its first line, 1-based.
    pub(super) start_line: u32,
    /// Its start column, when known (`None`: any column).
    pub(super) start_column: Option<u32>,
}
