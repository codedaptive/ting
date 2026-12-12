// codechi:test rit
//! Query through the binary, against the shared indexed fixture.

use super::support::{fixture, masked, ccting, Outcome};
use crate::process_slot::process_slot;
use serde_json::Value;
use ::cli_support::UNICODE_GLYPHS;
use ::shared::test_support::TempDir;
use ::tool_support::project::IndexedProject;
use ::search::search::rank::search_results_json;

#[test]
fn validation_text_answer_shows_kind_location_and_signature() {
    let _slot = process_slot(false);
    let p = fixture();
    let r = p.run(&["query", "util"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert!(r.out.contains("Search Results for \"util\":\n"), "{r:?}");
    assert!(r.out.contains("function    util\n  src/util.ts:1\n"), "{r:?}");
    let project = IndexedProject::open(&p.repo()).unwrap();
    let hits = project.search_nodes_js_limit("util", &[], 11.0).unwrap();
    let hit = hits.iter().find(|hit| hit.node.name == "util").unwrap();
    if let Some(signature) = hit.node.signature.as_deref().filter(|s| !s.is_empty()) {
        assert!(r.out.contains(&format!("  {signature}\n")), "{r:?}");
    }
    project.close().unwrap();
}

#[test]
fn validation_json_answer_matches_the_owner_search_results() {
    let _slot = process_slot(false);
    let p = fixture();
    let r = p.run(&["query", "util", "--json"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    let project = IndexedProject::open(&p.repo()).unwrap();
    let hits = project.search_nodes_js_limit("util", &[], 11.0).unwrap();
    assert!(!hits.is_empty() && hits.len() <= 10, "vacuity and no cut: {}", hits.len());
    let expected: Value = serde_json::from_str(&search_results_json(&hits)).unwrap();
    let actual: Value = serde_json::from_str(&r.out).unwrap();
    // One object (SPEC-ting-server rule 53): the results, then the finished fixture index's state.
    assert_eq!(actual.as_object().unwrap().keys().collect::<Vec<_>>(), ["results", "indexState", "saved"], "{actual}");
    assert_eq!(actual["results"], expected);
    assert!(r.out.find("\"node\"").unwrap() < r.out.find("\"score\"").unwrap());
    project.close().unwrap();
}

#[test]
fn validation_text_limit_cuts_hits_and_reports_truncation_on_stdout() {
    let _slot = process_slot(false);
    let r = fixture().run(&["query", "setState", "--limit", "1"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert_eq!(r.out.matches("function    setState").count(), 1, "{r:?}");
    assert!(r.out.contains("Results truncated at 1; pass --limit to widen.\n"), "{r:?}");
}

#[test]
fn validation_json_limit_cuts_hits_and_reports_truncation_on_stderr() {
    let _slot = process_slot(false);
    let r = fixture().run(&["query", "setState", "--limit", "1", "--json"]);
    assert_eq!(r.code, 0, "{r:?}");
    let value: Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(value["results"].as_array().unwrap().len(), 1);
    assert_eq!(r.err, "Results truncated at 1; pass --limit to widen.\n");
}

#[test]
fn validation_no_hit_prints_the_info_message() {
    let _slot = process_slot(false);
    let r = masked(fixture().run(&["query", "unlikely_missing_symbol_92837"]));
    assert_eq!(
        (r.code, r.out.as_str(), r.err.as_str()),
        (0, "ℹ No results found for \"unlikely_missing_symbol_92837\"\n\nIndex: [state]\n", "")
    );
}

#[test]
fn validation_unknown_kind_does_not_override_a_kind_in_the_query_text() {
    let _slot = process_slot(false);
    let r = fixture().run(&["query", "kind:function util", "--kind", "bogus"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert!(r.out.contains("function    util\n"), "{r:?}");
}

#[test]
fn validation_unknown_kind_without_a_text_kind_returns_no_results() {
    let _slot = process_slot(false);
    let r = masked(fixture().run(&["query", "zzz", "--kind", "bogus"]));
    assert_eq!((r.code, r.out.as_str(), r.err.as_str()), (0, "ℹ No results found for \"zzz\"\n\nIndex: [state]\n", ""));
    let json = fixture().run(&["query", "zzz", "--kind", "bogus", "--json"]);
    assert_eq!((json.code, json.err.as_str()), (0, ""), "{json:?}");
    let value: Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["results", "indexState", "saved"], "{value}");
    assert_eq!(value["results"], serde_json::json!([]));
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
}

#[test]
fn validation_search_error_is_reported_on_stderr() {
    let _slot = process_slot(false);
    let p = fixture();
    let project = IndexedProject::open(&p.repo()).unwrap();
    let error = project.search_nodes_js_limit("kind:function", &[], f64::NAN + 1.0)
        .expect_err("vacuity: the owner search must fail");
    project.close().unwrap();
    assert_eq!(
        p.run(&["query", "kind:function", "--limit", "abc"]),
        Outcome { code: 1, out: String::new(), err: format!("{} Search failed: {error}\n", UNICODE_GLYPHS.err) },
    );
}

#[test]
fn validation_uninitialized_project_is_reported_on_stderr() {
    let _slot = process_slot(false);
    let tmp = TempDir::new("nav-query-uninitialized");
    let r = ccting(&tmp.path, &tmp.join("state"), &[], &["query", "util"]);
    assert_eq!(r.code, 1, "{r:?}");
    assert_eq!(r.out, "");
    assert_eq!(r.err, format!("✗ Ting not initialized in {}\n", tmp.path.display()));
}

#[test]
fn validation_query_help_is_printed_without_an_index() {
    let _slot = process_slot(false);
    let tmp = TempDir::new("nav-query-help");
    let r = ccting(&tmp.path, &tmp.join("state"), &[], &["query", "-h"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert!(r.out.contains("query [options] <search>"), "{r:?}");
    assert!(r.out.contains("Search for symbols in the codebase"), "{r:?}");
    assert!(r.out.contains("(default: \"10\")"), "{r:?}");
}

#[test]
#[ignore = "tools-search-raw-kind: fork sends the unknown kind to search with NaN"]
fn validation_unknown_kind_and_nan_limit_report_the_forks_datatype_mismatch() {
    let _slot = process_slot(false);
    let r = fixture().run(&["query", "zzz", "--kind", "bogus", "--limit", "abc"]);
    assert_eq!(r.code, 1, "{r:?}");
    assert!(r.err.contains("Search failed: datatype mismatch"), "{r:?}");
}

#[test]
#[ignore = "tools-search-raw-kind: fork sends the unknown kind to search with Infinity"]
fn validation_unknown_kind_and_infinite_limit_report_the_forks_datatype_mismatch() {
    let _slot = process_slot(false);
    let huge = "9".repeat(400);
    let r = fixture().run(&["query", "zzz", "--kind", "bogus", "--limit", &huge]);
    assert_eq!(r.code, 1, "{r:?}");
    assert!(r.err.contains("Search failed: datatype mismatch"), "{r:?}");
}
