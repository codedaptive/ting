// codechi:test rit
use super::inbound_file_edges::inbound_file_edges;
use ::graph::graph::reader::InMemoryGraph;
use ::shared::{Edge, EdgeKind, Language, NodeKind};
use ::tool_support::project::test_project::node;

fn edge(source: &str, target: &str, kind: EdgeKind, line: u32) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: Some(line),
        column: None,
        provenance: None,
    }
}

fn graph() -> InMemoryGraph {
    let ts = Language::Typescript;
    InMemoryGraph::new(
        vec![
            node("core", NodeKind::Function, "src/core.ts", ts),
            node("core_helper", NodeKind::Function, "src/core.ts", ts),
            node("user", NodeKind::Function, "src/user.ts", ts),
            node("user_file", NodeKind::File, "src/user.ts", ts),
            node("spec", NodeKind::Function, "test/core.test.ts", ts),
        ],
        vec![
            edge("spec", "core", EdgeKind::Calls, 3),
            edge("user", "core", EdgeKind::Calls, 9),
            edge("user", "core", EdgeKind::References, 2),
            // Left out: a `contains` edge, an edge from the same file and one whose source node is missing.
            edge("user_file", "core", EdgeKind::Contains, 1),
            edge("core_helper", "core", EdgeKind::Calls, 5),
            edge("ghost", "core", EdgeKind::Calls, 7),
        ],
        vec![],
    )
}

#[test]
fn zut_inbound_file_edges() {
    // (row, file, expected (source, source file, kind, target) in order)
    let rows: Vec<(&str, &str, Vec<(&str, &str, &str, &str)>)> = vec![
        (
            "cross-file edges into the file, by source file then kind",
            "src/core.ts",
            vec![
                ("user", "src/user.ts", "calls", "core"),
                ("user", "src/user.ts", "references", "core"),
                ("spec", "test/core.test.ts", "calls", "core"),
            ],
        ),
        ("a file nothing points into", "test/core.test.ts", vec![]),
        ("a file not in the graph", "src/none.ts", vec![]),
    ];
    let graph = graph();
    for (row, file, expected) in rows {
        let inbound = inbound_file_edges(&graph, file);
        let got: Vec<(&str, &str, &str, &str)> = inbound
            .iter()
            .map(|(edge, source_file, target)| {
                (edge.source.as_str(), source_file.as_str(), edge.kind.as_str(), target.id.as_str())
            })
            .collect();
        assert_eq!(got, expected, "{row}");
    }
}
