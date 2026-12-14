//! isAmbientExport and hasExportDeclaration, fork 4fdda779 languages/typescript.ts:108-143. The kernel's copy
//! (kernel/src/tsjs/mod.rs is_ambient_export) is private, and the kernel is used unchanged.

use ::tree_sitter::Node;

/// Whether `node` is declared in a `declare module 'x' { … }` or `declare global { … }` body, which exports it
/// without an `export` keyword, unless a block on the way holds an export declaration of its own.
/// `declare namespace X` is not one: X belongs to its file.
pub(crate) fn is_ambient_export(node: Node) -> bool {
    let mut current = node.parent();
    while let Some(ancestor) = current {
        if ancestor.kind() == "statement_block" && has_export_declaration(ancestor) {
            return false;
        }
        if ancestor.kind() == "ambient_declaration" && declares_module_or_global(ancestor) {
            return true;
        }
        current = ancestor.parent();
    }
    false
}

/// `declare global` is the keyword and a bare block, with no field names; `declare module 'x'` names a string.
fn declares_module_or_global(ambient: Node) -> bool {
    if ambient.children(&mut ambient.walk()).any(|child| child.kind() == "global") {
        return true;
    }
    ambient.named_child(0).is_some_and(|declared| {
        declared.kind() == "module"
            && declared
                .child_by_field_name("name")
                .is_some_and(|name| name.kind() == "string")
    })
}

/// A statement in `block` that exports by name or by assignment (`export {…}`, `export =`, `export default x`),
/// not by declaring.
fn has_export_declaration(block: Node) -> bool {
    block
        .named_children(&mut block.walk())
        .any(|statement| statement.kind() == "export_statement" && statement.child_by_field_name("declaration").is_none())
}
