// codechi:test rit
//! Raw kind filtering preserves the search pipeline and JavaScript limit behavior.

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::search::search::rank::SearchResult;

use ::tool_support::project::test_project::{file_record, node, TestProject};

type Answer = Result<Vec<(String, f64)>, String>;

fn project(label: &str) -> TestProject {
    let named = |id: &str, kind: NodeKind, name: &str| Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, "src/a.rs", Language::Rust)
    };
    let rows = [
        named("a", NodeKind::Function, "signInWithGoogle"),
        named("b", NodeKind::Method, "signIn"),
        named("c", NodeKind::Function, "render"),
    ];
    let project = TestProject::with_rows(
        label, &rows, &[], &[file_record("src/a.rs", Language::Rust, 3)], true,
    );
    assert!(project.open().search_nodes_js_limit("", &[NodeKind::Class], 11.0).unwrap().is_empty());
    project
}

fn ranked(answer: Result<Vec<SearchResult>, String>) -> Answer {
    answer.map(|hits| hits.into_iter().map(|hit| (hit.node.id, hit.score)).collect())
}

#[test]
fn rit_raw_kind_unknown_normal_limit_returns_no_rows() {
    let fixture = project("raw-kind-empty");
    let open = fixture.open();
    assert!(!open.search_nodes_js_limit("signIn", &[], 11.0).unwrap().is_empty());
    assert_eq!(ranked(open.search_nodes_js_limit_raw_kind("signIn", Some("bogus"), 11.0)), Ok(vec![]));
}

#[test]
fn rit_raw_kind_unknown_nan_filter_only_reports_datatype_mismatch() {
    let fixture = project("raw-kind-filter-nan");
    let open = fixture.open();
    let actual = ranked(open.search_nodes_js_limit_raw_kind("", Some("bogus"), f64::NAN));
    assert_eq!(actual, Err("datatype mismatch".into()));
    assert_eq!(actual, ranked(open.search_nodes_js_limit("", &[NodeKind::Class], f64::NAN)));
}

#[test]
fn rit_raw_kind_unknown_nan_existing_name_reaches_like_limit() {
    let fixture = project("raw-kind-like-nan");
    let open = fixture.open();
    let actual = ranked(open.search_nodes_js_limit_raw_kind("signIn", Some("bogus"), f64::NAN));
    assert_eq!(actual, Err("datatype mismatch".into()));
    assert_eq!(actual, ranked(open.search_nodes_js_limit("signIn", &[NodeKind::Class], f64::NAN)));
}

#[test]
fn rit_raw_kind_impossible_name_returns_before_nan_limit() {
    let fixture = project("raw-kind-impossible-name");
    let open = fixture.open();
    let actual = ranked(open.search_nodes_js_limit_raw_kind("name:zzznothing foo", Some("bogus"), f64::NAN));
    assert_eq!(actual, Ok(vec![]));
    assert_eq!(actual, ranked(open.search_nodes_js_limit("name:zzznothing foo", &[NodeKind::Class], f64::NAN)));
}

#[test]
fn rit_raw_kind_unknown_matches_absent_kind_across_queries_and_limits() {
    let fixture = project("raw-kind-sweep");
    let open = fixture.open();
    for query in ["", "signIn", "rendr", "lang:rust"] {
        for limit in [11.0, 1.0, f64::NAN, f64::INFINITY, 2.5] {
            assert_eq!(
                ranked(open.search_nodes_js_limit_raw_kind(query, Some("bogus"), limit)),
                ranked(open.search_nodes_js_limit(query, &[NodeKind::Class], limit)),
                "query {query:?}, limit {limit}"
            );
        }
    }
}

#[test]
fn rit_raw_kind_unknown_unions_with_query_kind() {
    let fixture = project("raw-kind-union");
    let open = fixture.open();
    let expected = ranked(open.search_nodes_js_limit("kind:function signIn", &[], 11.0));
    assert!(!expected.as_ref().unwrap().is_empty());
    assert_eq!(ranked(open.search_nodes_js_limit_raw_kind("kind:function signIn", Some("bogus"), 11.0)), expected);
}

#[test]
fn rit_raw_kind_known_matches_typed_kind() {
    let fixture = project("raw-kind-known");
    let open = fixture.open();
    for query in ["", "signIn", "render", "lang:rust"] {
        for limit in [11.0, 1.0, f64::NAN] {
            assert_eq!(
                ranked(open.search_nodes_js_limit_raw_kind(query, Some("function"), limit)),
                ranked(open.search_nodes_js_limit(query, &[NodeKind::Function], limit)),
                "query {query:?}, limit {limit}"
            );
        }
    }
}

#[test]
fn rit_raw_kind_none_and_empty_match_unfiltered_search() {
    let fixture = project("raw-kind-none");
    let open = fixture.open();
    for query in ["", "signIn", "rendr", "lang:rust"] {
        for limit in [11.0, 1.0, f64::NAN] {
            let expected = ranked(open.search_nodes_js_limit(query, &[], limit));
            for kind in [None, Some("")] {
                assert_eq!(ranked(open.search_nodes_js_limit_raw_kind(query, kind, limit)), expected,
                    "query {query:?}, kind {kind:?}, limit {limit}");
            }
        }
    }
}

#[test]
fn rit_raw_kind_names_are_case_sensitive() {
    let fixture = project("raw-kind-case");
    let open = fixture.open();
    let actual = ranked(open.search_nodes_js_limit_raw_kind("signIn", Some("Function"), 11.0));
    assert_eq!(actual, ranked(open.search_nodes_js_limit("signIn", &[NodeKind::Class], 11.0)));
    assert_ne!(actual, ranked(open.search_nodes_js_limit("signIn", &[NodeKind::Function], 11.0)));
}
