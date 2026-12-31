// codechi:test rit
use super::{keep_shown, NeighbourRows};
use crate::handlers::test_graph::edge;
use crate::handlers::test_graph::symbol;
use ::shared::{Edge, EdgeKind, Node, NodeKind};

fn site(source: &str, line: u32) -> Edge {
    Edge { line: Some(line), ..edge(source, "t", EdgeKind::Calls) }
}

fn nodes(ids: &[&str]) -> Vec<Node> {
    ids.iter().map(|id| symbol(id, NodeKind::Function, id, "src/a.rs", 1)).collect()
}

#[test]
fn keep_shown_adds_the_printed_neighbours_and_their_call_sites() {
    // Sites: a has two, c and d one each, b and e none.
    let found = NeighbourRows {
        sites: [("a", vec![site("a", 1), site("a", 2)]), ("c", vec![site("c", 3)]), ("d", vec![site("d", 4)])]
            .into_iter()
            .map(|(id, edges)| (id.to_string(), edges))
            .collect(),
        ..NeighbourRows::default()
    };
    // (case, inside, outside, take, shown node ids, shown edges as (source, line))
    let rows: [(&str, &[&str], &[&str], usize, &[&str], &[(&str, u32)]); 3] = [
        ("take cuts inside and outside", &["a", "b", "c"], &["d", "e"], 1, &["a", "d"], &[("a", 1), ("a", 2), ("d", 4)]),
        ("sites of a node past take are left out", &["a", "b", "c"], &[], 2, &["a", "b"], &[("a", 1), ("a", 2)]),
        ("a shown node with no sites adds no edge", &["b"], &["e"], 5, &["b", "e"], &[]),
    ];
    for (case, inside, outside, take, want_nodes, want_edges) in rows {
        let mut shown = (Vec::new(), Vec::new());
        keep_shown(&found, &nodes(inside), &nodes(outside), take, &mut shown);
        let got_nodes: Vec<&str> = shown.0.iter().map(|n| n.id.as_str()).collect();
        let got_edges: Vec<(&str, u32)> =
            shown.1.iter().map(|e| (e.source.as_str(), e.line.unwrap_or(0))).collect();
        assert_eq!(got_nodes, want_nodes, "{case}: nodes");
        assert_eq!(got_edges, want_edges, "{case}: edges");
    }
}
