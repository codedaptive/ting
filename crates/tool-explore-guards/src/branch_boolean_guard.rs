//! A short-circuit operator constrains only its right operand, never the expression evaluating its left.
use crate::{branch_condition_text, BranchGuard};
use tree_sitter::Node;
pub(crate) fn branch_boolean_guard(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let mut cursor = parent.walk();
    let kids = parent.named_children(&mut cursor).collect::<Vec<_>>();
    let kotlin = matches!(parent.kind(), "conjunction_expression" | "disjunction_expression");
    let (left, right) = if kotlin {
        (*kids.first()?, *kids.last()?)
    } else {
        (parent.child_by_field_name("left")?, parent.child_by_field_name("right")?)
    };
    if right.id() != child.id() || left.id() == right.id() {
        return None;
    }
    let op = if kotlin {
        if parent.kind() == "conjunction_expression" {
            "&&"
        } else {
            "||"
        }
    } else {
        let mut walk = parent.walk();
        let operator = parent
            .children(&mut walk)
            .find(|n| !n.is_named() && matches!(&source[n.byte_range()], "&&" | "||" | "and" | "or"))
            .map(|n| &source[n.byte_range()]);
        operator?
    };
    let text = branch_condition_text(Some(left), source);
    (!text.is_empty()).then_some(BranchGuard { text, negated: matches!(op, "||" | "or") })
}
