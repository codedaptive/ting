use graph_memory::InMemoryGraph;
use shared_model::NodeKind;

use tool_support_lookup::file_symbol_nodes::file_symbol_nodes;

#[test]
fn file_symbol_nodes_keeps_symbols_of_the_file_in_line_order() {
    let a = "src/a.rs";
    let rows = [
        (
            "file, import and export dropped; function, class and method kept",
            vec![
                shared_model::fixtures::node("file", NodeKind::File, "a.rs", "a.rs", a, shared_model::Language::Rust, 1),
                shared_model::fixtures::node("imp", NodeKind::Import, "std", "std", a, shared_model::Language::Rust, 2),
                shared_model::fixtures::node("exp", NodeKind::Export, "out", "out", a, shared_model::Language::Rust, 3),
                shared_model::fixtures::node("f", NodeKind::Function, "run", "run", a, shared_model::Language::Rust, 4),
                shared_model::fixtures::node("c", NodeKind::Class, "Shape", "Shape", a, shared_model::Language::Rust, 5),
                shared_model::fixtures::node("m", NodeKind::Method, "area", "area", a, shared_model::Language::Rust, 6),
            ],
            a,
            vec!["f", "c", "m"],
        ),
        (
            "a node in another file is absent",
            vec![
                shared_model::fixtures::node("f", NodeKind::Function, "run", "run", a, shared_model::Language::Rust, 4),
                shared_model::fixtures::node("other", NodeKind::Function, "elsewhere", "elsewhere", "src/b.rs", shared_model::Language::Rust, 1),
            ],
            a,
            vec!["f"],
        ),
        (
            "result is in the reader's start-line order",
            vec![
                shared_model::fixtures::node("late", NodeKind::Function, "late", "late", a, shared_model::Language::Rust, 30),
                shared_model::fixtures::node("early", NodeKind::Function, "early", "early", a, shared_model::Language::Rust, 10),
                shared_model::fixtures::node("mid", NodeKind::Function, "mid", "mid", a, shared_model::Language::Rust, 20),
            ],
            a,
            vec!["early", "mid", "late"],
        ),
        (
            "nodes on one line stay in nodes_by_file's (start line, id) order",
            vec![
                shared_model::fixtures::node("t2", NodeKind::Function, "tie_b", "tie_b", a, shared_model::Language::Rust, 20),
                shared_model::fixtures::node("t1", NodeKind::Function, "tie_a", "tie_a", a, shared_model::Language::Rust, 20),
            ],
            a,
            vec!["t1", "t2"],
        ),
        ("a path with no nodes", vec![shared_model::fixtures::node("f", NodeKind::Function, "run", "run", a, shared_model::Language::Rust, 4)], "src/none.rs", vec![]),
    ];
    for (row, nodes, path, expected) in rows {
        let graph = InMemoryGraph::new(nodes, vec![], vec![]);
        let ids: Vec<String> = file_symbol_nodes(&graph, path).into_iter().map(|n| n.id).collect();
        assert_eq!(ids, expected, "row: {row}");
    }
}
