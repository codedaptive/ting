// codechi:test zit
//! `visit_named_children`: the main visitor over a node's named children in source order, as the pinned walker's
//! `for (i < node.namedChildCount) visitNode(node.namedChild(i))` loops do (f2b04c92 tree-sitter.ts:1621-1624).

use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;

fn names_after_file(source: &str, pick: fn(::tree_sitter::Node) -> ::tree_sitter::Node) -> Vec<String> {
    with_context(source, &Config::default(), |ctx, root| {
        ctx.visit_named_children(pick(root));
        ctx.result.nodes[1..].iter().map(|n| n.name.clone()).collect()
    })
}

// tree-sitter.ts:1621-1624: every named child is dispatched, in source order.
#[test]
fn each_named_child_is_visited_in_source_order() {
    assert_eq!(names_after_file("fn b() {}\nfn a() {}\n", |root| root), ["b", "a"]);
}

// tree-sitter.ts:1621-1624: the node itself is not dispatched, only what it holds, at any depth the visitor reaches.
#[test]
fn the_node_itself_is_not_visited() {
    let names = names_after_file("fn outer() { fn inner() {} }\n", |root| root.named_child(0).unwrap());
    assert_eq!(names, ["inner"]);
}
