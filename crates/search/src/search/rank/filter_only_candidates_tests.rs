// codechi:test zit
//! `filter_only_candidates`: a query that is only filters.

use super::candidate_filters::CandidateFilters;
use super::filter_only_candidates::filter_only_candidates;
use super::rank_fixture::{catalog, ids, node, of_kind};
use ::shared::NodeKind;

#[test]
fn every_admitted_node_by_name_then_answer_key_scored_one() {
    let nodes = [
        node("b", "beta", "a.rs"),
        node("A", "Zed", "a.rs"),
        node("a2", "alpha", "b.rs"),
        node("a1", "alpha", "a.rs"),
        of_kind(NodeKind::Class, node("c", "alpha", "c.rs")),
    ];
    let functions = CandidateFilters {
        kinds: vec![NodeKind::Function],
        ..CandidateFilters::default()
    };
    let got = filter_only_candidates(&catalog(&nodes), &functions, 10, 0, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&got, |c| &c.id), ["A", "a1", "a2", "b"]);
    assert!(got.iter().all(|c| c.score == 1.0));
    let page = filter_only_candidates(&catalog(&nodes), &functions, 2, 1, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&page, |c| &c.id), ["a1", "a2"]);

    let nodes: Vec<_> = (1..=4).map(|i| ::shared::Node {
        start_line: i,
        ..node(&format!("n{}", 5 - i), "same", "same.rs")
    }).collect();
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let page = filter_only_candidates(&catalog(&rows), &functions, 2, 1, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
        assert_eq!(ids(&page, |c| &c.id), ["n3", "n2"], "reversed {reversed}");
    }
}
