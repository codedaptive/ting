//! Raw kind filtering preserves the search pipeline and JavaScript limit behavior.

use search_api::SearchRead;
use search_api::SearchResult;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

use ::tool_support_project::test_project::{file_record, node, TestProject};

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

fn rit_raw_kind_unknown_normal_limit_returns_no_rows() {
    let fixture = project("raw-kind-empty");
    let open = fixture.open();
    assert!(!open.search_nodes_js_limit("signIn", &[], 11.0).unwrap().is_empty());
    assert_eq!(ranked(open.search_nodes_js_limit_raw_kind("signIn", Some("bogus"), 11.0)), Ok(vec![]));
}

fn nan_limit(label: &str, query: &str, expected: Answer) {
    let fixture = project(label);
    let open = fixture.open();
    let actual = ranked(open.search_nodes_js_limit_raw_kind(query, Some("bogus"), f64::NAN));
    assert_eq!(actual, expected);
    assert_eq!(actual, ranked(open.search_nodes_js_limit(query, &[NodeKind::Class], f64::NAN)));
}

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

fn rit_raw_kind_unknown_unions_with_query_kind() {
    let fixture = project("raw-kind-union");
    let open = fixture.open();
    let expected = ranked(open.search_nodes_js_limit("kind:function signIn", &[], 11.0));
    assert!(!expected.as_ref().unwrap().is_empty());
    assert_eq!(ranked(open.search_nodes_js_limit_raw_kind("kind:function signIn", Some("bogus"), 11.0)), expected);
}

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

fn rit_raw_kind_names_are_case_sensitive() {
    let fixture = project("raw-kind-case");
    let open = fixture.open();
    let actual = ranked(open.search_nodes_js_limit_raw_kind("signIn", Some("Function"), 11.0));
    assert_eq!(actual, ranked(open.search_nodes_js_limit("signIn", &[NodeKind::Class], 11.0)));
    assert_ne!(actual, ranked(open.search_nodes_js_limit("signIn", &[NodeKind::Function], 11.0)));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, nan_limit;
        rit_raw_kind_unknown_nan_filter_only_reports_datatype_mismatch: ("raw-kind-filter-nan", "", Err("datatype mismatch".into())),
        rit_raw_kind_unknown_nan_existing_name_reaches_like_limit: ("raw-kind-like-nan", "signIn", Err("datatype mismatch".into())),
        rit_raw_kind_impossible_name_returns_before_nan_limit: ("raw-kind-impossible-name", "name:zzznothing foo", Ok(vec![])),
    );
    scenarios!(cases;
        rit_raw_kind_unknown_normal_limit_returns_no_rows,
        rit_raw_kind_unknown_matches_absent_kind_across_queries_and_limits,
        rit_raw_kind_unknown_unions_with_query_kind,
        rit_raw_kind_known_matches_typed_kind,
        rit_raw_kind_none_and_empty_match_unfiltered_search,
        rit_raw_kind_names_are_case_sensitive,
    );
}
