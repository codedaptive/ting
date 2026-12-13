//! Swift property facts: the bound name, `let`, and computed (f2b04c92 tree-sitter.ts:295-325).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// `(name, is_let, is_computed)`. The name is the first `simple_identifier` of the name pattern, breadth first
/// and bounded at 40 visits as the pin bounds it; a tuple pattern gives its first. A computed property has a
/// getter block and no stored value, so it is never a constant.
pub fn swift_property_info<'t>(node: Node<'t>, source: &WalkSource<'_>) -> (Option<Node<'t>>, bool, bool) {
    let mut cursor = node.walk();
    let children: Vec<Node> = node.named_children(&mut cursor).collect();
    let pattern = node.child_by_field_name("name").or_else(|| {
        children
            .iter()
            .copied()
            .find(|c| matches!(c.kind(), "value_binding_pattern" | "pattern"))
    });
    let is_let = children
        .iter()
        .find(|c| c.kind() == "value_binding_pattern")
        .is_some_and(|binding| source.node_text(*binding).trim_start().starts_with("let"));
    let is_computed = children
        .iter()
        .any(|c| matches!(c.kind(), "computed_property" | "protocol_property_requirements"));
    (pattern.and_then(first_simple_identifier), is_let, is_computed)
}

fn first_simple_identifier(node: Node) -> Option<Node> {
    let mut queue = std::collections::VecDeque::from([node]);
    for _ in 0..40 {
        let next = queue.pop_front()?;
        if next.kind() == "simple_identifier" {
            return Some(next);
        }
        let mut cursor = next.walk();
        queue.extend(next.named_children(&mut cursor));
    }
    None
}
