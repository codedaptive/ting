// codechi:test rit
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::render_node_section;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::tool_support::folder::sparse_top_of;

const LIB: &str = "pub struct Circle {}\nimpl Circle {\n    pub fn area(&self) -> f64 {\n        helper()\n    }\n}\nfn helper() -> f64 { 1.0 }\n";

fn nodes() -> Vec<Node> {
    vec![
        symbol("c", NodeKind::Struct, "Circle", "src/lib.rs", 1),
        Node {
            end_line: 5,
            ..symbol("a", NodeKind::Method, "area", "src/lib.rs", 3)
        },
        Node {
            end_line: 7,
            ..symbol("h", NodeKind::Function, "helper", "src/lib.rs", 7)
        },
    ]
}

#[test]
fn rit_a_leaf_shows_its_numbered_source_and_its_trail() {
    let nodes = nodes();
    let edges = [
        edge("c", "a", EdgeKind::Contains),
        edge("a", "h", EdgeKind::Calls),
    ];
    let project = source_project("section-leaf", &[("src/lib.rs", LIB)], &nodes, &edges);
    let opened = project.open();
    let top = sparse_top_of(&default_vcs(), opened.root());
    let text = render_node_section(&opened, &top, &nodes[1], true);
    assert_eq!(
        text,
        "**area** (method)\n\n**Location:** src/lib.rs:3\n\n```rust\n3\t    pub fn area(&self) -> f64 {\n4\t        helper()\n5\t    }\n```\n\
         **Trail — node any of these to follow it (no Read needed)**\n**Calls →** helper (src/lib.rs:7)"
    );
    let bare = render_node_section(&opened, &top, &nodes[2], false);
    assert_eq!(
        bare,
        "**helper** (function)\n\n**Location:** src/lib.rs:7\n\
         **Trail — node any of these to follow it (no Read needed)**\n**Called by ←** area (src/lib.rs:3)"
    );
}

#[test]
fn rit_a_container_shows_its_members() {
    let nodes = nodes();
    let edges = [edge("c", "a", EdgeKind::Contains)];
    let project = source_project("section-container", &[("src/lib.rs", LIB)], &nodes, &edges);
    let opened = project.open();
    let top = sparse_top_of(&default_vcs(), opened.root());
    let text = render_node_section(&opened, &top, &nodes[0], true);
    assert!(
        text.contains("\n\n**Members (1):**\n\n- area (method):3\n\n> Structural outline only."),
        "{text}"
    );
}
