//! nix.ts:24-29 `getDirectCalleeName`: the function one apply expression applies, whatever its form.

use super::{js_trimmed, unwrap_variable_expression};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The trimmed text of `node`'s `function` field (else its first named child), a variable read as its identifier.
pub(crate) fn direct_callee_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let function = node.child_by_field_name("function").or_else(|| node.named_child(0))?;
    Some(js_trimmed(source.node_text(unwrap_variable_expression(function))).to_owned())
}
