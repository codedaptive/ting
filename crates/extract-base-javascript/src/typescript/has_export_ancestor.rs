//! The export_statement ancestor walk of isExported, fork 4fdda779 languages/typescript.ts:266-275 and
//! javascript.ts:66-72.

use ::tree_sitter::Node;

/// Whether any ancestor is an `export_statement`, however deep: `export const X = () => {…}` exports the
/// arrow function three levels below it.
pub(crate) fn has_export_ancestor(node: Node) -> bool {
    let mut current = node.parent();
    while let Some(ancestor) = current {
        if ancestor.kind() == "export_statement" {
            return true;
        }
        current = ancestor.parent();
    }
    false
}
