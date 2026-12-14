//! Query through the binary, against the shared indexed fixture.

use search_api::SearchRead;
use super::support::{fixture, masked, ccting, Outcome};
use crate::process_slot::process_slot;
use serde_json::Value;
use ::cli_support_terminal::UNICODE_GLYPHS;
use ::shared::test_support::TempDir;
use ::tool_support_project::IndexedProject;
use ::search_rank::search_results_json;

fn validation_text_answer_shows_kind_location_and_signature() {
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

fn validation_json_answer_matches_the_owner_search_results() {
    let p = fixture();
    let r = p.run(&["query", "util", "--json"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    let project = IndexedProject::open(&p.repo()).unwrap();
    let hits = project.search_nodes_js_limit("util", &[], 11.0).unwrap();
    assert!(!hits.is_empty() && hits.len() <= 10, "vacuity and no cut: {}", hits.len());
    let expected: Value = serde_json::from_str(&search_results_json(&hits)).unwrap();
    let actual: Value = serde_json::from_str(&r.out).unwrap();
    // One object (SPEC-ting-server rule 53): the results, then the finished fixture index's state.
    assert_eq!(actual.as_object().unwrap().keys().collect::<Vec<_>>(), ["results", "indexState"], "{actual}");
    assert_eq!(actual["results"], expected);
    assert!(r.out.find("\"node\"").unwrap() < r.out.find("\"score\"").unwrap());
    project.close().unwrap();
}

fn validation_text_limit_cuts_hits_and_reports_truncation_on_stdout() {
    let r = fixture().run(&["query", "setState", "--limit", "1"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert_eq!(r.out.matches("function    setState").count(), 1, "{r:?}");
    assert!(r.out.contains("Results truncated at 1; pass --limit to widen.\n"), "{r:?}");
}

fn validation_json_limit_cuts_hits_and_reports_truncation_on_stderr() {
    let r = fixture().run(&["query", "setState", "--limit", "1", "--json"]);
    assert_eq!(r.code, 0, "{r:?}");
    let value: Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(value["results"].as_array().unwrap().len(), 1);
    assert_eq!(r.err, "Results truncated at 1; pass --limit to widen.\n");
}

fn validation_no_hit_prints_the_info_message() {
    let r = masked(fixture().run(&["query", "unlikely_missing_symbol_92837"]));
    assert_eq!(
        (r.code, r.out.as_str(), r.err.as_str()),
        (0, "ℹ No results found for \"unlikely_missing_symbol_92837\"\n\nIndex: [state]\n", "")
    );
}

fn validation_unknown_kind_does_not_override_a_kind_in_the_query_text() {
    let r = fixture().run(&["query", "kind:function util", "--kind", "bogus"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert!(r.out.contains("function    util\n"), "{r:?}");
}

fn validation_unknown_kind_without_a_text_kind_returns_no_results() {
    let r = masked(fixture().run(&["query", "zzz", "--kind", "bogus"]));
    assert_eq!((r.code, r.out.as_str(), r.err.as_str()), (0, "ℹ No results found for \"zzz\"\n\nIndex: [state]\n", ""));
    let json = fixture().run(&["query", "zzz", "--kind", "bogus", "--json"]);
    assert_eq!((json.code, json.err.as_str()), (0, ""), "{json:?}");
    let value: Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["results", "indexState"], "{value}");
    assert_eq!(value["results"], serde_json::json!([]));
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
}

fn validation_search_error_is_reported_on_stderr() {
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

fn validation_uninitialized_project_is_reported_on_stderr() {
    let tmp = TempDir::new("nav-query-uninitialized");
    let _guard = crate::process::State::new(&tmp.join("state"));
    let r = ccting(&tmp.path, &tmp.join("state"), &[], &["query", "util"]);
    assert_eq!(r.code, 1, "{r:?}");
    assert_eq!(r.out, "");
    assert_eq!(r.err, format!("✗ Ting not initialized in {}\n", tmp.path.display()));
}

fn validation_query_help_is_printed_without_an_index() {
    let tmp = TempDir::new("nav-query-help");
    let _guard = crate::process::State::new(&tmp.join("state"));
    let r = ccting(&tmp.path, &tmp.join("state"), &[], &["query", "-h"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    assert!(r.out.contains("query [options] <search>"), "{r:?}");
    assert!(r.out.contains("Search for symbols in the codebase"), "{r:?}");
    assert!(r.out.contains("(default: \"10\")"), "{r:?}");
}

#[test]
fn query_results_and_diagnostics() {
    let _slot = process_slot(false);
    let _fixtures = super::support::Fixtures;
    check_cases![
        validation_text_answer_shows_kind_location_and_signature,
        validation_json_answer_matches_the_owner_search_results,
        validation_text_limit_cuts_hits_and_reports_truncation_on_stdout,
        validation_json_limit_cuts_hits_and_reports_truncation_on_stderr,
        validation_no_hit_prints_the_info_message,
        validation_unknown_kind_does_not_override_a_kind_in_the_query_text,
        validation_unknown_kind_without_a_text_kind_returns_no_results,
        validation_search_error_is_reported_on_stderr,
        validation_uninitialized_project_is_reported_on_stderr,
        validation_query_help_is_printed_without_an_index,
    ];
}

#[test]
#[ignore = "tools-search-raw-kind: fork sends the unknown kind with NaN or Infinity"]
fn unknown_kind_with_nonfinite_limit() {
    let _slot = process_slot(false);
    let _fixtures = super::support::Fixtures;
    let huge = "9".repeat(400);
    crate::cases::table(&[("NaN", "abc"), ("Infinity", huge.as_str())], |_, limit| {
        let r = fixture().run(&["query", "zzz", "--kind", "bogus", "--limit", limit]);
        assert_eq!(r.code, 1, "{r:?}");
        assert!(r.err.contains("Search failed: datatype mismatch"), "{r:?}");
    });
}
