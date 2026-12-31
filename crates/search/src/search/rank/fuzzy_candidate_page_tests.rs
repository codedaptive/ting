// codechi:test zit
//! `fuzzy_candidate_page`: the fuzzy fallback with its follow-up cap (names looked up) and its stop (results
//! wanted) given explicitly, as the fork's `candidates.slice(0, cap)` (queries.ts:2021) and `results.length >=
//! limit` (:2026, :2048).

use super::candidate_filters::CandidateFilters;
use super::fuzzy_candidate_page::fuzzy_candidate_page;
use super::rank_fixture::{catalog, ids, node};
use super::node_catalog::NodeCatalog;
use crate::search::query::FieldFilters;

fn fixture_nodes() -> Vec<::shared::Node> {
    vec![
        node("z", "zeta", "a.rs"),
        node("b1", "beta", "a.rs"),
        node("m", "meta", "a.rs"),
        node("b2", "beta", "b.rs"),
        node("far", "delta", "a.rs"),
    ]
}

fn fixture() -> NodeCatalog {
    catalog(&fixture_nodes())
}

fn fuzzy(cap: usize, stop: usize) -> Vec<String> {
    let got = fuzzy_candidate_page(&fixture(), "xeta", &CandidateFilters::default(), || cap, stop, &|ids| super::rank_fixture::nodes_of(&fixture_nodes(), ids)).unwrap();
    ids(&got, |c| &c.id)
}

#[test]
fn with_field_filters_the_cap_is_never_read() {
    // The fork caps only without `path:`/`name:` filters (queries.ts:2021): every near name passing them is tried.
    for fields in [
        FieldFilters { paths: vec!["b.rs".into()], names: vec![] },
        FieldFilters { paths: vec![], names: vec!["eta".into()] },
    ] {
        let filters = CandidateFilters {
            fields: Some(fields.clone()),
            ..CandidateFilters::default()
        };
        let got = fuzzy_candidate_page(
            &fixture(),
            "xeta",
            &filters,
            || panic!("cap read with field filters"),
            usize::MAX,
            &|ids| super::rank_fixture::nodes_of(&fixture_nodes(), ids),
        ).unwrap();
        let expected: &[&str] = if fields.paths.is_empty() { &["b1", "b2", "m", "z"] } else { &["b2"] };
        assert_eq!(ids(&got, |c| &c.id), expected, "{fields:?}");
    }
}

#[test]
fn the_cap_bounds_the_names_looked_up() {
    assert_eq!(fuzzy(usize::MAX, usize::MAX), ["b1", "b2", "m", "z"]);
    assert_eq!(fuzzy(2, usize::MAX), ["b1", "b2", "m"]);
    assert!(fuzzy(0, usize::MAX).is_empty());
}

#[test]
fn the_stop_ends_the_scan_inside_a_name_or_before_any() {
    assert_eq!(fuzzy(usize::MAX, 1), ["b1"]);
    assert_eq!(fuzzy(usize::MAX, 3), ["b1", "b2", "m"]);
    assert!(fuzzy(usize::MAX, 0).is_empty());
    assert_eq!(fuzzy(1, 3), ["b1", "b2"]);

    let nodes: Vec<_> = (1..=7).map(|i| ::shared::Node {
        start_line: i,
        ..node(&format!("n{}", 8 - i), "beta", "same.rs")
    }).collect();
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let got = fuzzy_candidate_page(&catalog(&rows), "xeta", &CandidateFilters::default(), || 10, 10, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
        assert_eq!(ids(&got, |c| &c.id), ["n7", "n6", "n5", "n4", "n3"], "reversed {reversed}");
    }
}
