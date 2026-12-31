// codechi:test rit
use ::graph::graph::reader::InMemoryGraph;
use ::shared::NodeKind;

use super::file_symbol_nodes::file_symbol_nodes;
use crate::handlers::test_graph::symbol;

#[test]
fn file_symbol_nodes_keeps_symbols_of_the_file_in_line_order() {
    let a = "src/a.rs";
    let rows = [
        (
            "file, import and export dropped; function, class and method kept",
            vec![
                symbol("file", NodeKind::File, "a.rs", a, 1),
                symbol("imp", NodeKind::Import, "std", a, 2),
                symbol("exp", NodeKind::Export, "out", a, 3),
                symbol("f", NodeKind::Function, "run", a, 4),
                symbol("c", NodeKind::Class, "Shape", a, 5),
                symbol("m", NodeKind::Method, "area", a, 6),
            ],
            a,
            vec!["f", "c", "m"],
        ),
        (
            "a node in another file is absent",
            vec![
                symbol("f", NodeKind::Function, "run", a, 4),
                symbol("other", NodeKind::Function, "elsewhere", "src/b.rs", 1),
            ],
            a,
            vec!["f"],
        ),
        (
            "result is in the reader's start-line order",
            vec![
                symbol("late", NodeKind::Function, "late", a, 30),
                symbol("early", NodeKind::Function, "early", a, 10),
                symbol("mid", NodeKind::Function, "mid", a, 20),
            ],
            a,
            vec!["early", "mid", "late"],
        ),
        (
            "nodes on one line stay in nodes_by_file's (start line, id) order",
            vec![
                symbol("t2", NodeKind::Function, "tie_b", a, 20),
                symbol("t1", NodeKind::Function, "tie_a", a, 20),
            ],
            a,
            vec!["t1", "t2"],
        ),
        (
            "a path with no nodes",
            vec![symbol("f", NodeKind::Function, "run", a, 4)],
            "src/none.rs",
            vec![],
        ),
    ];
    for (row, nodes, path, expected) in rows {
        let graph = InMemoryGraph::new(nodes, vec![], vec![]);
        let ids: Vec<String> = file_symbol_nodes(&graph, path)
            .into_iter()
            .map(|n| n.id)
            .collect();
        assert_eq!(ids, expected, "row: {row}");
    }
}
