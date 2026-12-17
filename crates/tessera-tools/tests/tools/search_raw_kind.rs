//! Raw kind searches through the public indexed-project API.

use search_api::SearchRead;
use search_api::SearchResult;
use ::shared_model::NodeKind;

use crate::indexed_repo::IndexedRepo;

type Answer = Result<Vec<(String, f64)>, String>;

/// The repository every test here reads, indexed once.
fn fixture() -> &'static IndexedRepo {
    let repo = IndexedRepo::shared("raw-kind", &[("src/a.rs", "pub fn alpha() {}\npub fn alphabet() {}\n")]);
    let open = repo.project();
    assert!(open.search_nodes_js_limit("", &[NodeKind::Class], 11.0).unwrap().is_empty());
    assert!(!open.search_nodes_js_limit("alpha", &[NodeKind::Function], 11.0).unwrap().is_empty());
    repo
}

fn ranked(answer: Result<Vec<SearchResult>, String>) -> Answer {
    answer.map(|hits| hits.into_iter().map(|hit| (hit.node.id, hit.score)).collect())
}

fn rit_unknown_kind_returns_no_rows_for_existing_text() {
    let repo = fixture();
    let open = repo.project();
    assert_eq!(ranked(open.search_nodes_js_limit_raw_kind("alpha", Some("bogus"), 11.0)), Ok(vec![]));
}

fn rit_unknown_kind_nan_filter_only_reports_datatype_mismatch() {
    let repo = fixture();
    let open = repo.project();
    let actual = ranked(open.search_nodes_js_limit_raw_kind("", Some("bogus"), f64::NAN));
    assert_eq!(actual, Err("datatype mismatch".into()));
    assert_eq!(actual, ranked(open.search_nodes_js_limit("", &[NodeKind::Class], f64::NAN)));
}

fn rit_unknown_kind_unions_with_text_kind_filter() {
    let repo = fixture();
    let open = repo.project();
    let expected = ranked(open.search_nodes_js_limit("kind:function alpha", &[], 11.0));
    assert!(!expected.as_ref().unwrap().is_empty());
    assert_eq!(ranked(open.search_nodes_js_limit_raw_kind("kind:function alpha", Some("bogus"), 11.0)), expected);
}

fn rit_known_kind_matches_typed_kind() {
    let repo = fixture();
    let open = repo.project();
    for query in ["", "alpha", "lang:rust"] {
        for limit in [11.0, 1.0, f64::NAN] {
            assert_eq!(
                ranked(open.search_nodes_js_limit_raw_kind(query, Some("function"), limit)),
                ranked(open.search_nodes_js_limit(query, &[NodeKind::Function], limit)),
                "query {query:?}, limit {limit}"
            );
        }
    }
}

fn rit_absent_and_empty_kind_match_unfiltered_search() {
    let repo = fixture();
    let open = repo.project();
    for query in ["", "alpha", "lang:rust"] {
        for limit in [11.0, 1.0, f64::NAN] {
            let expected = ranked(open.search_nodes_js_limit(query, &[], limit));
            for kind in [None, Some("")] {
                assert_eq!(ranked(open.search_nodes_js_limit_raw_kind(query, kind, limit)), expected,
                    "query {query:?}, kind {kind:?}, limit {limit}");
            }
        }
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_unknown_kind_returns_no_rows_for_existing_text,
        rit_unknown_kind_nan_filter_only_reports_datatype_mismatch,
        rit_unknown_kind_unions_with_text_kind_filter,
        rit_known_kind_matches_typed_kind,
        rit_absent_and_empty_kind_match_unfiltered_search,
    );
}
