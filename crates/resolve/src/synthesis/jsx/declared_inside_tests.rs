// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::declared_inside::declared_inside;

fn at(id: &str, kind: NodeKind, file: &str, (start, end): (u32, u32)) -> Node {
    let mut n = node(id, kind, "Row", "Row", file, Language::Jsx, start);
    n.end_line = end;
    n
}

fn table() -> Node {
    let mut n = node("table", NodeKind::Function, "Table", "Table", "src/a.jsx", Language::Jsx, 2);
    n.end_line = 5;
    n
}

#[test]
fn a_child_inside_the_parent_is_itself() {
    // 4fdda779 callback-synthesizer.ts:2292-2295.
    let inner = at("inner", NodeKind::Component, "src/a.jsx", (3, 3));
    assert_eq!(declared_inside(&MemoryContext::default(), "Row", &table(), inner).map(|n| n.id), Some("inner".into()));
}

#[test]
fn a_child_elsewhere_gives_way_to_the_component_the_parent_declares() {
    // 4fdda779 callback-synthesizer.ts:2296-2297: `const Row = ({ row }) => <tr />` in a table's body.
    let mut ctx = MemoryContext::default();
    ctx.add_node(at("outer", NodeKind::Function, "src/a.jsx", (1, 1)));
    ctx.add_node(at("inner", NodeKind::Component, "src/a.jsx", (4, 4)));
    let outer = at("outer", NodeKind::Function, "src/a.jsx", (1, 1));
    assert_eq!(declared_inside(&ctx, "Row", &table(), outer).map(|n| n.id), Some("inner".into()));
}

#[test]
fn a_local_that_is_no_component_renders_nothing() {
    // 4fdda779 callback-synthesizer.ts:2286-2290: any other local is no node.
    let mut ctx = MemoryContext::default();
    ctx.add_node(at("value", NodeKind::Variable, "src/a.jsx", (3, 3)));
    ctx.add_node(at("other", NodeKind::Component, "src/b.jsx", (3, 3)));
    let elsewhere = at("elsewhere", NodeKind::Function, "src/c.jsx", (1, 1));
    assert_eq!(declared_inside(&ctx, "Row", &table(), elsewhere), None);
}
