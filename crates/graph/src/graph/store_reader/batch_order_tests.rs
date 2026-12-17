// codechi:test rit
//! `in_id_order`: batch edges grouped by the asked id's first position, each group in the single-id read's order.

use ::shared::Edge;
use ::shared::EdgeKind as E;
use crate::graph::test_support::edge;

use super::batch_order::in_id_order;

fn show(edges: &[Edge]) -> Vec<String> {
    edges
        .iter()
        .map(|e| {
            format!(
                "{}>{}:{}:{:?}:{:?}",
                e.source, e.kind, e.target, e.line, e.column
            )
        })
        .collect()
}

#[test]
fn outgoing_groups_by_source_then_kind_text_target_line_column() {
    let mut edges = vec![
        edge("A", "X", E::TypeOf, Some(1)),
        edge("B", "Y", E::Calls, Some(1)),
        edge("A", "X", E::Calls, Some(2)),
        Edge {
            column: Some(3),
            ..edge("A", "X", E::Calls, Some(2))
        },
        edge("A", "W", E::Calls, None),
        edge("A", "X", E::References, None),
    ];
    in_id_order(&mut edges, &["B", "A", "B"], true);
    assert_eq!(
        show(&edges),
        [
            "B>calls:Y:Some(1):None",
            "A>calls:W:None:None",
            "A>calls:X:Some(2):None",
            "A>calls:X:Some(2):Some(3)",
            "A>references:X:None:None",
            "A>type_of:X:Some(1):None",
        ]
    );
}

#[test]
fn incoming_groups_by_target_then_kind_text_source() {
    let mut edges = vec![
        edge("Z", "T", E::Calls, Some(1)),
        edge("A", "U", E::Calls, Some(1)),
        edge("A", "T", E::References, Some(1)),
        edge("B", "T", E::Calls, Some(1)),
    ];
    in_id_order(&mut edges, &["T", "U"], false);
    let got: Vec<String> = edges
        .iter()
        .map(|e| format!("{}<{}", e.target, e.source))
        .collect();
    assert_eq!(got, ["T<B", "T<Z", "T<A", "U<A"]);
}
