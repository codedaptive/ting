//! The grammar reads a qualified type after `New` as members read through a `New` of its first name
//! (4fdda779 tree-sitter.ts:7040-7049, isVbSplitNew).

use ::tree_sitter::Node;

/// Whether `node`, a member access's object, is `New System` of `New System.Drawing.Size(…)` or `New Ns` of
/// `New Ns.Holder`: an object creation with no arguments, no initializer and no array type. A value's `New` has
/// its parentheses (`New Holder().Normal`), which the grammar reads as an array type.
pub(crate) fn is_vb_split_new(node: Node) -> bool {
    node.kind() == "object_creation_expression"
        && node.child_by_field_name("arguments").is_none()
        && node.child_by_field_name("initializer").is_none()
        && node.child_by_field_name("type").is_none_or(|t| t.kind() != "array_type")
}
