//! A function's declared return type as a chainable class name (kotlin.ts:20-58 at 4fdda779,
//! extractKotlinReturnType). The grammar has no fields, so the type is the first `user_type` or `nullable_type`
//! after `function_value_parameters`; an extension receiver's type sits before the parameters.

use ::extract_base::is_js_whitespace;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// Types no chained call can be made on.
const NON_CLASS_RETURN: [&str; 2] = ["Unit", "Nothing"];

/// None for an inferred return, a body or `where` clause reached first, a lambda type, `Unit` or `Nothing`.
pub(super) fn extract_kotlin_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut seen_params = false;
    for child in node.named_children(&mut node.walk()) {
        match child.kind() {
            "function_value_parameters" => seen_params = true,
            _ if !seen_params => {}
            "function_body" | "type_constraints" => return None,
            "user_type" | "nullable_type" => return class_name(child, source),
            _ => {}
        }
    }
    None
}

fn class_name(ty: Node, source: &WalkSource<'_>) -> Option<String> {
    let user_type = if ty.kind() == "nullable_type" {
        first_named(ty, "user_type").unwrap_or(ty)
    } else {
        ty
    };
    let id = first_named(user_type, "type_identifier").unwrap_or(user_type);
    let name = source.node_text(id).trim_matches(is_js_whitespace);
    let mut chars = name.chars();
    let identifier = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    (identifier && !NON_CLASS_RETURN.contains(&name)).then(|| name.to_string())
}

fn first_named<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    node.named_children(&mut node.walk()).find(|child| child.kind() == kind)
}
