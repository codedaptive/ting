//! `filter_only_candidates`: a query that is only filters.

use crate::fixture::catalog;
use search_rows::{ids, node, of_kind};
use ::shared_model::NodeKind;
use search_catalog::filter_only_candidates;
use search_catalog::CandidateFilters;

#[test]
fn every_admitted_node_by_name_in_byte_order_then_row_order_scored_one() {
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
    let got = filter_only_candidates(&catalog(&nodes), &functions, 10, 0);
    // `Zed` sorts before lower case; the two `alpha` functions keep row order.
    assert_eq!(ids(&got, |c| &c.id), ["A", "a2", "a1", "b"]);
    assert!(got.iter().all(|c| c.score == 1.0));
    let page = filter_only_candidates(&catalog(&nodes), &functions, 2, 1);
    assert_eq!(ids(&page, |c| &c.id), ["a2", "a1"]);
}
