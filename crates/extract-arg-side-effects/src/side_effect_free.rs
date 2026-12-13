//! `side_effect_free`: whether one argument expression is free of side effects (SPEC rule 64, reason 5).

use super::expression_form::ExpressionForm;
use ::tree_sitter::Node;

/// True when `node` is free of side effects, judged by its language's `form` of each kind, all the way down:
/// comments are skipped, and one effectful sub-expression makes the whole effectful.
pub(super) fn side_effect_free(node: Node, form: fn(&str) -> ExpressionForm) -> bool {
    match form(node.kind()) {
        ExpressionForm::Plain => true,
        ExpressionForm::Operands => node
            .named_children(&mut node.walk())
            .filter(|child| !child.is_extra())
            .all(|child| side_effect_free(child, form)),
        ExpressionForm::Field(field) => node.child_by_field_name(field).is_some_and(|child| side_effect_free(child, form)),
        ExpressionForm::Effectful => false,
    }
}
