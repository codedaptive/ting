//! A property's node kind by enclosing scope (kotlin.ts:92-126 at 4fdda779, kotlinPropertyKind). A singleton
//! `object`, a `companion object` and the top level hold shared values (`val` constant, `var` variable); a class,
//! interface or enum instance property is a field.

use super::kotlin_binding_is_val::kotlin_binding_is_val;
use super::kotlin_property_name::kotlin_property_name;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// None when the declaration mints no node: destructuring, an empty name, or a local inside a function body,
/// `init` block, lambda, control-structure body or accessor.
pub(super) fn kotlin_property_kind(node: Node, source: &WalkSource<'_>) -> Option<NodeKind> {
    if source.byte_range(kotlin_property_name(node)?).is_empty() {
        return None;
    }
    let mut parent = node.parent();
    while let Some(scope) = parent {
        match scope.kind() {
            "function_body" | "function_declaration" | "lambda_literal" | "anonymous_initializer"
            | "control_structure_body" | "getter" | "setter" => return None,
            "companion_object" | "object_declaration" => break,
            "class_declaration" => return Some(NodeKind::Field),
            _ => parent = scope.parent(),
        }
    }
    Some(if kotlin_binding_is_val(node, source) { NodeKind::Constant } else { NodeKind::Variable })
}
