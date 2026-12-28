// codechi:test zut
use super::outside_focus_lines::outside_focus_lines;
use ::shared::NodeKind;
use crate::handlers::test_graph::symbol;
use std::collections::HashMap;

#[test]
fn outside_focus_lines_caps_the_list_with_whole_remainders() {
    let nodes = [
        symbol("a", NodeKind::Function, "a", "lib/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/b.rs", 2),
    ];
    let labels = HashMap::from([("a".into(), "import".into())]);
    assert_eq!(outside_focus_lines(&nodes, &labels, 1.5), "## Outside focus (2)\n\n- a (function) - lib/a.rs:1 — via import\n- … +1 more; pass limit: 2 to show all.");
    assert!(!outside_focus_lines(&nodes, &labels, 2.0).contains("more"));
    let many: Vec<_> = (0..101)
        .map(|n| symbol(&format!("n{n}"), NodeKind::Function, &format!("n{n}"), &format!("lib/n{n}.rs"), 1))
        .collect();
    let text = outside_focus_lines(&many, &labels, 1.0);
    assert!(text.ends_with("- … +100 more; pass limit: 100 for the most (the CLI --limit 101 shows all)."), "{text}");
}
