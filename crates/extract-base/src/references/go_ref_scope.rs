//! Go keeps repeated function-value uses per lexical scope when the unit also binds that name.
//! Ported from f2b04c92 function-ref.ts goFnRefSite/goScopedFnRefScopes.

use crate::references::go_local_binding;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub fn go_ref_scope(node: Node, name: &str, source: &WalkSource<'_>) -> Option<usize> {
    let mut scope = None;
    let mut literal = None;
    let mut unit = None;
    let mut current = Some(node);
    while let Some(node) = current {
        if scope.is_none()
            && matches!(
                node.kind(),
                "block"
                    | "if_statement"
                    | "for_statement"
                    | "expression_switch_statement"
                    | "type_switch_statement"
                    | "select_statement"
                    | "expression_case"
                    | "default_case"
                    | "type_case"
                    | "communication_case"
            )
        {
            scope = Some(node.id());
        }
        if matches!(node.kind(), "function_declaration" | "method_declaration") {
            unit = Some(node);
            break;
        }
        if node.kind() == "func_literal" {
            literal = Some(node);
        }
        current = node.parent();
    }
    let unit = unit.or(literal)?;
    go_local_binding(unit, name, source).then_some(scope.unwrap_or(usize::MAX))
}
