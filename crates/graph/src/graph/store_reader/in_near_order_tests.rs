// codechi:test rit
//! Batched edges retain their read order within each requested near end.

use ::shared::Edge;
use ::shared::EdgeKind as E;
use crate::graph::test_support::edge;

use super::in_near_order::in_near_order;

fn show(edges: &[Edge]) -> Vec<String> {
    edges
        .iter()
        .map(|e| format!("{}>{}:{}:{:?}:{:?}", e.source, e.kind, e.target, e.line, e.column))
        .collect()
}

#[test]
fn outgoing_groups_by_source_without_sorting_far_ends() {
    let mut edges = vec![
        edge("A", "Z", E::Calls, None),
        edge("A", "Y", E::Calls, None),
        edge("A", "C", E::References, None),
        edge("B", "X", E::Calls, None),
    ];
    in_near_order(&mut edges, &["B", "A"], true);
    assert_eq!(
        show(&edges),
        [
            "B>calls:X:None:None",
            "A>calls:Z:None:None",
            "A>calls:Y:None:None",
            "A>references:C:None:None",
        ]
    );
}

#[test]
fn incoming_groups_by_target_without_sorting_far_ends() {
    let mut edges = vec![
        edge("Z", "A", E::Calls, None),
        edge("Y", "A", E::Calls, None),
        edge("C", "A", E::References, None),
        edge("X", "B", E::Calls, None),
    ];
    in_near_order(&mut edges, &["B", "A"], false);
    assert_eq!(
        show(&edges),
        [
            "X>calls:B:None:None",
            "Z>calls:A:None:None",
            "Y>calls:A:None:None",
            "C>references:A:None:None",
        ]
    );
}

#[test]
fn interleaved_kinds_keep_their_input_order() {
    let mut edges = vec![
        edge("A", "X", E::References, None),
        edge("A", "X", E::Calls, None),
    ];
    in_near_order(&mut edges, &["A"], true);
    assert_eq!(show(&edges), ["A>references:X:None:None", "A>calls:X:None:None"]);
}

#[test]
fn unrequested_near_ends_sort_last_in_input_order() {
    let mut edges = vec![
        edge("Z", "X", E::References, None),
        edge("A", "X", E::Calls, None),
        edge("Y", "X", E::Calls, None),
        edge("B", "X", E::Calls, None),
    ];
    in_near_order(&mut edges, &["B", "A"], true);
    assert_eq!(
        show(&edges),
        [
            "B>calls:X:None:None",
            "A>calls:X:None:None",
            "Z>references:X:None:None",
            "Y>calls:X:None:None",
        ]
    );
}

#[test]
fn repeated_near_id_uses_its_first_position() {
    let mut edges = vec![edge("A", "X", E::Calls, None), edge("B", "X", E::Calls, None)];
    in_near_order(&mut edges, &["B", "A", "B"], true);
    assert_eq!(show(&edges), ["B>calls:X:None:None", "A>calls:X:None:None"]);
}

#[test]
fn positions_do_not_reorder_edges_within_a_near_end() {
    let mut edges = vec![
        Edge { column: Some(9), ..edge("A", "X", E::Calls, Some(9)) },
        Edge { column: Some(1), ..edge("A", "X", E::Calls, Some(9)) },
        edge("A", "X", E::Calls, Some(1)),
    ];
    in_near_order(&mut edges, &["A"], true);
    assert_eq!(
        show(&edges),
        [
            "A>calls:X:Some(9):Some(9)",
            "A>calls:X:Some(9):Some(1)",
            "A>calls:X:Some(1):None",
        ]
    );
}
