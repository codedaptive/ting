use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use graph_reader::contracts::rows::edge;
use crate::indexed_graph::graph_project;
use ::project_fake::test_graph::symbol;

use ::tool_node_details::container_outline;

fn rit_members_are_listed_by_line_without_imports() {
    // The shape of golden node/mcp-client.txt.
    let nodes = [
        symbol("c", NodeKind::Struct, "McpClient", "src/clients.rs", 44),
        Node {
            signature: Some("(&self) -> bool".into()),
            ..symbol("w", NodeKind::Method, "wired", "src/clients.rs", 262)
        },
        symbol("d", NodeKind::Method, "detected", "src/clients.rs", 79),
        symbol("i", NodeKind::Import, "std", "src/clients.rs", 1),
    ];
    let edges = [
        edge("c", "w", EdgeKind::Contains, None),
        edge("c", "d", EdgeKind::Contains, None),
        edge("c", "i", EdgeKind::Contains, None),
    ];
    let project = graph_project("outline", &nodes, &edges);
    assert_eq!(
        container_outline(&project.open(), &nodes[0]),
        "**Members (2):**\n\n- detected (method):79\n- wired (method):262 — `(&self) -> bool`"
    );
    assert_eq!(container_outline(&project.open(), &nodes[1]), "");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_members_are_listed_by_line_without_imports,
    );
}
