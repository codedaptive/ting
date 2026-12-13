//! The fork's `cfmlConstructedComponent` (cfscript.ts, #2652).

use super::{created_component, is_component_path};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The component a call's receiver constructs: `new a.b.Batch()` (its constructor path, whitespace removed) or a
/// component `createObject(…)`, parenthesized or not. `None` for any other receiver.
pub(crate) fn constructed_component(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut expr = node;
    while expr.kind() == "parenthesized_expression" {
        expr = expr.named_child(0)?;
    }
    if expr.kind() != "new_expression" {
        return created_component(expr, source);
    }
    let name: String = expr
        .child_by_field_name("constructor")
        .map_or_else(String::new, |c| source.node_text(c).split_whitespace().collect());
    is_component_path(&name).then_some(name)
}
