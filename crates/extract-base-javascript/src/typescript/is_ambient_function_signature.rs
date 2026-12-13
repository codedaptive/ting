//! isAmbientFunctionSignature, fork 4fdda779 languages/typescript.ts:145-183. The kernel's copy
//! (kernel/src/tsjs/mod.rs is_ambient_function_signature) is private, and the kernel is used unchanged.

use ::tree_sitter::Node;

/// Whether a bodiless `function_signature` is a function's declaration rather than an overload of the
/// implementation after it: a `declare function`, one in a `declare global` body, a declaration file's
/// (`.d.ts`, `.d.mts`, `.d.cts`, any case) own, and one in a declaration file's `declare module 'x'` body.
/// Never a namespace's (`declare namespace`, `module Foo {}`), nor one in an ordinary module file's
/// `declare module` body, which augments the package's module.
pub(crate) fn is_ambient_function_signature(node: Node, file_path: &str) -> bool {
    if node.kind() != "function_signature" {
        return false;
    }
    let declaration_file = ::shared::is_declaration_file(file_path);
    let mut ambient = false;
    let mut current = node.parent();
    while let Some(ancestor) = current {
        match ancestor.kind() {
            "internal_module" => return false,
            // `declare module 'x'`; `module Foo {}` is a namespace.
            "module" => {
                return declaration_file
                    && ancestor
                        .child_by_field_name("name")
                        .is_some_and(|name| name.kind() == "string");
            }
            "ambient_declaration" => ambient = true,
            _ => {}
        }
        current = ancestor.parent();
    }
    ambient || declaration_file
}
