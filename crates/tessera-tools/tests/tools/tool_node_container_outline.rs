use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::container_outline;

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
        edge("c", "w", EdgeKind::Contains),
        edge("c", "d", EdgeKind::Contains),
        edge("c", "i", EdgeKind::Contains),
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
