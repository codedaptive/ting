//! A function's signature, `(params): ReturnType` (kotlin.ts:497-524 at 4fdda779, getSignature): the parameters,
//! then the first type node after them before the body or `where` clause, found positionally.

use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// None when the declaration has no `function_value_parameters`.
pub(super) fn kotlin_signature(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut params = None;
    let mut return_type = None;
    for child in node.named_children(&mut node.walk()) {
        if child.kind() == "function_value_parameters" {
            params = Some(child);
            continue;
        }
        if params.is_none() {
            continue;
        }
        match child.kind() {
            "function_body" | "type_constraints" => break,
            "user_type" | "nullable_type" | "function_type" => {
                return_type = Some(child);
                break;
            }
            _ => {}
        }
    }
    let params = source.node_text(params?);
    Some(match return_type {
        Some(ty) => format!("{params}: {}", source.node_text(ty)),
        None => params.to_string(),
    })
}
