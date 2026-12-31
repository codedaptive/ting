// codechi:test zit
use std::collections::HashMap;

use ::shared::NodeKind;
use crate::handlers::test_graph::symbol;

use super::format_node_list::format_node_list;

#[test]
fn the_list_has_the_forks_title_count_and_lines() {
    let nodes = [
        symbol("a", NodeKind::Function, "main", "src/main.rs", 15),
        symbol("b", NodeKind::Method, "new", "src/shape.rs", 2),
    ];
    let labels = HashMap::from([("b".to_string(), "instantiation".to_string())]);
    assert_eq!(
        format_node_list(&nodes, "Callers of run", &labels, &HashMap::new(), &Default::default()),
        "**Callers of run (2 found)**\n\n- main (function) - src/main.rs:15\n- new (method) - src/shape.rs:2 — via instantiation"
    );
}
