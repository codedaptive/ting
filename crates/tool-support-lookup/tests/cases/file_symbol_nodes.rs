use graph_memory::InMemoryGraph;
use shared::NodeKind;

use graph_reader::contracts::rows as row;
use tool_support_lookup::file_symbol_nodes::file_symbol_nodes;

#[test]
fn file_symbol_nodes_keeps_symbols_of_the_file_in_line_order() {
    let a = "src/a.rs";
    let rows = [
        (
            "file, import and export dropped; function, class and method kept",
            vec![
                row::node("file", NodeKind::File, "a.rs", "a.rs", a, shared::Language::Rust, 1),
                row::node("imp", NodeKind::Import, "std", "std", a, shared::Language::Rust, 2),
                row::node("exp", NodeKind::Export, "out", "out", a, shared::Language::Rust, 3),
                row::node("f", NodeKind::Function, "run", "run", a, shared::Language::Rust, 4),
                row::node("c", NodeKind::Class, "Shape", "Shape", a, shared::Language::Rust, 5),
                row::node("m", NodeKind::Method, "area", "area", a, shared::Language::Rust, 6),
            ],
            a,
            vec!["f", "c", "m"],
        ),
        (
            "a node in another file is absent",
            vec![
                row::node("f", NodeKind::Function, "run", "run", a, shared::Language::Rust, 4),
                row::node("other", NodeKind::Function, "elsewhere", "elsewhere", "src/b.rs", shared::Language::Rust, 1),
            ],
            a,
            vec!["f"],
        ),
        (
            "result is in the reader's start-line order",
            vec![
                row::node("late", NodeKind::Function, "late", "late", a, shared::Language::Rust, 30),
                row::node("early", NodeKind::Function, "early", "early", a, shared::Language::Rust, 10),
                row::node("mid", NodeKind::Function, "mid", "mid", a, shared::Language::Rust, 20),
            ],
            a,
            vec!["early", "mid", "late"],
        ),
        (
            "nodes on one line stay in nodes_by_file's (start line, id) order",
            vec![
                row::node("t2", NodeKind::Function, "tie_b", "tie_b", a, shared::Language::Rust, 20),
                row::node("t1", NodeKind::Function, "tie_a", "tie_a", a, shared::Language::Rust, 20),
            ],
            a,
            vec!["t1", "t2"],
        ),
        ("a path with no nodes", vec![row::node("f", NodeKind::Function, "run", "run", a, shared::Language::Rust, 4)], "src/none.rs", vec![]),
    ];
    for (row, nodes, path, expected) in rows {
        let graph = InMemoryGraph::new(nodes, vec![], vec![]);
        let ids: Vec<String> = file_symbol_nodes(&graph, path).into_iter().map(|n| n.id).collect();
        assert_eq!(ids, expected, "row: {row}");
    }
}
