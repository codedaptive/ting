//! nix.ts:58-87 `isReturnedAttrsetMember`: whether a binding is a member of the attribute set the file evaluates to.

use ::tree_sitter::Node;

/// Walks from `node` to the root. False as soon as the path leaves a `let` other than through its body, crosses an
/// enclosing binding (a nested set's member), or sits in a function's formals; true if it then passed through an
/// attribute set. The fork's `attrset`, `rec_attrset` and `formals` names are kept beside the grammar's own.
pub(crate) fn is_returned_attrset_member(node: Node) -> bool {
    let mut current = node;
    let mut seen_returned_attrset = false;
    while let Some(parent) = current.parent() {
        if parent.kind() == "let_expression" {
            let body = parent.child_by_field_name("body").or_else(|| parent.child_by_field_name("expression"));
            if body != Some(current) {
                return false;
            }
        }
        if parent.kind() == "binding" && current != node {
            return false;
        }
        if matches!(parent.kind(), "formal_parameters" | "formals") {
            return false;
        }
        if matches!(parent.kind(), "attrset" | "rec_attrset" | "attrset_expression" | "rec_attrset_expression") {
            seen_returned_attrset = true;
        }
        current = parent;
    }
    seen_returned_attrset
}
