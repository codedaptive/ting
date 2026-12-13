//! The property a CommonJS export assignment binds a function to (f2b04c92 tree-sitter.ts:7336-7364, #1675).

use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_receivers::quoted_identifier;

/// `exports.NAME = <value>`, `module.exports.NAME = <value>` or `exports["NAME"] = <value>`: NAME, when `value` is
/// the assignment's whole right-hand side. JS family only; None for any other assignment.
pub fn commonjs_export_name(assignment: Node, value: Node, source: &WalkSource<'_>, language: Language) -> Option<String> {
    if !matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    ) {
        return None;
    }
    let right = assignment.child_by_field_name("right")?;
    if source.byte_range(right) != source.byte_range(value) {
        return None;
    }
    let left = assignment
        .child_by_field_name("left")
        .filter(|l| matches!(l.kind(), "member_expression" | "subscript_expression"))?;
    let object = left.child_by_field_name("object")?;
    if !matches!(source.node_text(object), "exports" | "module.exports") {
        return None;
    }
    if left.kind() == "subscript_expression" {
        return quoted_identifier(left.child_by_field_name("index"), source);
    }
    let property = left
        .child_by_field_name("property")
        .filter(|p| p.kind() == "property_identifier")?;
    Some(source.node_text(property).to_string())
}
