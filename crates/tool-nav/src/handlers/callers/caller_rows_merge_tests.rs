// codechi:test rit
use super::caller_rows::CallerRows;
use ::shared::{Edge, EdgeKind, Node, NodeKind, Provenance};
use ::tool_support::handlers::test_graph::{edge, symbol};

fn caller(id: &str, line: u32) -> Node {
    symbol(id, NodeKind::Function, id, "a.rs", line)
}

fn site(source: &str, kind: EdgeKind, line: u32, column: u32, provenance: Provenance) -> Edge {
    Edge { line: Some(line), column: Some(column), provenance: Some(provenance), ..edge(source, "t", kind) }
}

type Merge = (Vec<Node>, Vec<Edge>, Vec<&'static str>);

#[test]
fn merge() {
    // Each row: merges applied in order, then the kept (id, startLine), the kept (source, kind, line, column,
    // provenance), and the recursive ids, sorted.
    let rows: Vec<(&str, Vec<Merge>, Vec<(&str, u32)>, Vec<(&str, EdgeKind, u32, u32, Provenance)>, Vec<&str>)> = vec![
        (
            "a node met again keeps its first place and holds the last copy",
            vec![
                (vec![caller("x", 1), caller("y", 2)], vec![], vec![]),
                (vec![caller("x", 9)], vec![], vec![]),
            ],
            vec![("x", 9), ("y", 2)],
            vec![],
            vec![],
        ),
        (
            "an edge at the same site is kept once, the last copy held",
            vec![
                (vec![], vec![site("x", EdgeKind::Calls, 3, 4, Provenance::TreeSitter)], vec![]),
                (vec![], vec![site("y", EdgeKind::Calls, 5, 1, Provenance::Heuristic)], vec![]),
                (vec![], vec![site("x", EdgeKind::Calls, 3, 4, Provenance::Scip)], vec![]),
            ],
            vec![],
            vec![("x", EdgeKind::Calls, 3, 4, Provenance::Scip), ("y", EdgeKind::Calls, 5, 1, Provenance::Heuristic)],
            vec![],
        ),
        (
            "another line, column or kind is another site",
            vec![(
                vec![],
                vec![
                    site("x", EdgeKind::Calls, 3, 4, Provenance::TreeSitter),
                    site("x", EdgeKind::Calls, 7, 4, Provenance::TreeSitter),
                    site("x", EdgeKind::Calls, 3, 8, Provenance::TreeSitter),
                    site("x", EdgeKind::References, 3, 4, Provenance::TreeSitter),
                ],
                vec![],
            )],
            vec![],
            vec![
                ("x", EdgeKind::Calls, 3, 4, Provenance::TreeSitter),
                ("x", EdgeKind::Calls, 7, 4, Provenance::TreeSitter),
                ("x", EdgeKind::Calls, 3, 8, Provenance::TreeSitter),
                ("x", EdgeKind::References, 3, 4, Provenance::TreeSitter),
            ],
            vec![],
        ),
        (
            "recursion ids accumulate across merges",
            vec![
                (vec![caller("t", 1)], vec![], vec!["t"]),
                (vec![caller("u", 2)], vec![], vec!["u"]),
                (vec![caller("t", 1)], vec![], vec![]),
            ],
            vec![("t", 1), ("u", 2)],
            vec![],
            vec!["t", "u"],
        ),
    ];
    let mut failures = Vec::new();
    for (label, merges, nodes, edges, recursive) in rows {
        let mut kept = CallerRows::default();
        for (n, e, r) in merges {
            kept.merge(&n, &e, r.into_iter().map(String::from));
        }
        let got_nodes: Vec<(&str, u32)> = kept.nodes.iter().map(|n| (n.id.as_str(), n.start_line)).collect();
        let got_edges: Vec<(&str, EdgeKind, u32, u32, Provenance)> = kept
            .edges
            .iter()
            .map(|e| {
                (e.source.as_str(), e.kind, e.line.unwrap(), e.column.unwrap(), e.provenance.unwrap())
            })
            .collect();
        let mut got_recursive: Vec<&str> = kept.recursive.iter().map(String::as_str).collect();
        got_recursive.sort_unstable();
        if got_nodes != nodes || got_edges != edges || got_recursive != recursive {
            failures.push(format!("{label}: got {got_nodes:?} {got_edges:?} {got_recursive:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
