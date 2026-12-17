// codechi:test rit
use super::outside_focus_lines::outside_focus_lines;
use ::shared::NodeKind;
use crate::handlers::test_graph::symbol;
use std::collections::HashMap;

#[test]
fn counts_all_outside_nodes_but_caps_the_list_and_retains_fractional_remainders() {
    let nodes = [
        symbol("a", NodeKind::Function, "a", "lib/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/b.rs", 2),
    ];
    let labels = HashMap::from([("a".into(), "import".into())]);
    assert_eq!(outside_focus_lines(&nodes, &labels, 1.5), "## Outside focus (2)\n\n- a (function) - lib/a.rs:1 — via import\n- … +0.5 more (pass `limit` to widen)");
    assert!(!outside_focus_lines(&nodes, &labels, 2.0).contains("more"));
}
