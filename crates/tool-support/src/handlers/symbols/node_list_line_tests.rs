// codechi:test zit
use ::shared::NodeKind;
use crate::handlers::test_graph::symbol;

use super::node_list_line::node_list_line;

#[test]
fn a_line_names_the_node_its_place_and_any_label() {
    let node = symbol("a", NodeKind::Function, "run", "src/cli.rs", 31);
    assert_eq!(
        node_list_line(&node, None, None, false),
        "- run (function) - src/cli.rs:31"
    );
    assert_eq!(
        node_list_line(&node, Some("import"), None, false),
        "- run (function) - src/cli.rs:31 — via import"
    );
    let file = symbol("f", NodeKind::File, "cli.rs", "src/cli.rs", 0);
    assert_eq!(node_list_line(&file, None, None, false), "- cli.rs (file) - src/cli.rs");
}
