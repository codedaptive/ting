//! React components declared through a wrapper (f2b04c92 tree-sitter.ts:2475-2539).

use crate::variables::{is_styled_tag, REACT_COMPONENT_HOCS};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `Some(inner)` when `value` declares a component: `inner` is the inline render function (the first arrow or
/// function-expression argument of `memo`/`forwardRef`), `None` for a wrapper without one (`memo(Imported)`,
/// a styled-components tag). `None` overall when `value` is no recognized wrapper.
pub(crate) fn react_component_hoc<'t>(value: Node<'t>, source: &WalkSource<'_>) -> Option<Option<Node<'t>>> {
    if is_typed_styled_template(value, source) {
        return Some(None);
    }
    if value.kind() != "call_expression" {
        return None;
    }
    let callee = source.node_text(value.child_by_field_name("function")?);
    if is_styled_tag(callee) {
        return Some(None);
    }
    if !REACT_COMPONENT_HOCS.contains(&callee) {
        return None;
    }
    let inner = value.child_by_field_name("arguments").and_then(|args| {
        let mut cursor = args.walk();
        let found = args
            .named_children(&mut cursor)
            .find(|a| matches!(a.kind(), "arrow_function" | "function_expression"));
        found
    });
    Some(inner)
}

/// `styled.div<Props>\`…\`` parses as comparisons around the type argument: the leftmost operand is the tag,
/// against a `<`, and the rightmost the template, against `>` (or `>>` when the type ends in its own `<…>`).
fn is_typed_styled_template(value: Node, source: &WalkSource<'_>) -> bool {
    if value.kind() != "binary_expression" {
        return false;
    }
    let (tag_parent, tag) = outermost(value, "left");
    let (template_parent, template) = outermost(value, "right");
    let operator = |parent: Node| parent.child_by_field_name("operator").map(|o| o.kind());
    tag.is_some_and(|tag| is_styled_tag(source.node_text(tag)))
        && template.is_some_and(|t| t.kind() == "template_string")
        && operator(tag_parent) == Some("<")
        && operator(template_parent).is_some_and(|op| !op.is_empty() && op.bytes().all(|b| b == b'>'))
}

/// The operand at the end of a chain of binary expressions along `field`, with the expression holding it.
fn outermost<'t>(value: Node<'t>, field: &str) -> (Node<'t>, Option<Node<'t>>) {
    let mut parent = value;
    let mut operand = value.child_by_field_name(field);
    while let Some(next) = operand.filter(|n| n.kind() == "binary_expression") {
        parent = next;
        operand = next.child_by_field_name(field);
    }
    (parent, operand)
}
