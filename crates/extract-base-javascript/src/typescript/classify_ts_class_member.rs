//! classifyTsClassMember, fork 4fdda779 languages/typescript.ts:18-52; javascript.ts:12 reuses it.

use super::callable_field_value::callable_field_value;
use ::shared::NodeKind;
use ::tree_sitter::Node;

/// A class field is a method only when its value is callable (an arrow function, a function expression, or a
/// call wrapping one); any other field is a property. Every other method node stays a method.
pub(crate) fn classify_ts_class_member(node: Node) -> NodeKind {
    if !matches!(node.kind(), "public_field_definition" | "field_definition") {
        return NodeKind::Method;
    }
    match callable_field_value(node) {
        Some(_) => NodeKind::Method,
        None => NodeKind::Property,
    }
}
