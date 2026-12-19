use crate::database::counts::GraphCounts;

use super::hidden_totals_tests::sample;
use super::merged_hidden_graph::merged_hidden_graph;

#[test]
fn graph_subtracts_before_adding_local_rows() {
    let counts = |nodes, edges, files, pending_references| GraphCounts { nodes, edges, files, pending_references };
    for (base, expected) in [
        (counts(7, 8, 9, 10), counts(7, 8, 9, 9)),
        (counts(0, 1, 2, 3), counts(1, 2, 3, 4)),
    ] {
        assert_eq!(merged_hidden_graph(base, &sample(), counts(1, 2, 3, 4)), expected);
    }
}
