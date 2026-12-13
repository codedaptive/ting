//! `is_test`: the test and nested-in-test rules (fork orphans.ts `isTest`, `isTestByMark`, `TEST_NAME`).

use tool_orphans_graph::file_parse;
use super::has_mark::has_mark;
use super::has_mark::MarkSite;
use tool_orphans_graph::RunState;
use tool_orphans_graph::span_lines;
use tool_orphans_model::OrphanNode;
use regex::Regex;
use std::sync::LazyLock;
use store::StoreError;
use tool_support::queries_shared::TEST_PATH;

/// Test-function naming conventions: `testFoo` / `test_foo` / `test1` (XCTest, Rust, Python), `TestFoo` (Go).
static TEST_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^test[A-Z_0-9]|^Test[A-Z_]").unwrap_or_else(|err| panic!("invalid test name: {err}")));

/// Whether `s` is a test: its file is a test file (`TEST_PATH`); its name or attribute marks it; it lies inside
/// another symbol of its file that its name or attribute marks (read in `s`'s language); or, in Rust, it lies inside
/// a `#[cfg(test)]` module.
pub fn is_test(st: &mut RunState<'_>, s: &OrphanNode) -> Result<bool, StoreError> {
    let site = MarkSite { name: &s.name, path: &s.path, start_line: s.start_line, start_column: Some(s.start_column) };
    if TEST_PATH.is_match(&s.path) || is_test_by_mark(st, &site, &s.language) {
        return Ok(true);
    }
    for n in st.store.symbols_overlapping(&s.path, s.start_line, s.end_line)? {
        if n.id == s.id {
            continue;
        }
        let (start, end) = span_lines(&n.span);
        let encloses = start <= s.start_line && end >= s.end_line && (start < s.start_line || end > s.end_line);
        let site = MarkSite { name: &n.name, path: &n.path, start_line: start, start_column: None };
        if encloses && is_test_by_mark(st, &site, &s.language) {
            return Ok(true);
        }
    }
    if s.language != "rust" {
        return Ok(false);
    }
    Ok(file_parse(st, "rust", &s.path)
        .is_some_and(|parse| parse.cfg_test.iter().any(|r| r.start <= s.start_line && r.end >= s.end_line)))
}

/// The test rule by name or attribute, the attribute read as `language`'s.
fn is_test_by_mark(st: &mut RunState<'_>, site: &MarkSite<'_>, language: &str) -> bool {
    TEST_NAME.is_match(site.name) || has_mark(st, site, language, false)
}
