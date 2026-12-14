//! An import a language hook handled (f2b04c92 tree-sitter.ts:4775-4835).

use extract_base_context::Walker as _;
use crate::imports::{emit_php_use_refs, emit_py_from_import_refs, emit_ruby_require_refs, emit_rust_use_binding_refs};
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, ImportInfo, NodeExtra};

/// The hook's import node and, unless the hook owns it, the module reference; then each imported binding is
/// linked to its definition so an imported symbol used only in a non-call position still records a dependency:
/// TS/JS bindings, Python `from` names, Rust `use` paths, PHP `use` names and Ruby `require` files.
pub(crate) fn extract_hooked_import(ctx: &mut NativeWalker, node: Node, info: ImportInfo) {
    ctx.create_node(
        NodeKind::Import,
        &info.module_name,
        node,
        NodeExtra {
            signature: Some(info.signature),
            ..NodeExtra::default()
        },
    );
    if ctx.node_stack.last().is_none_or(|id| id.is_empty()) {
        return;
    }
    if !info.handled_refs && !info.module_name.is_empty() {
        ctx.add_ref(info.module_name, EdgeKind::Imports, node);
    }
    match (ctx.extractor.language(), node.kind()) {
        (Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts, _) => {
            ctx.emit_import_binding_refs(node)
        }
        (Language::Python, "import_from_statement") => emit_py_from_import_refs(ctx, node),
        (Language::Rust, "use_declaration") => emit_rust_use_binding_refs(ctx, node),
        (Language::Php, "namespace_use_declaration") => emit_php_use_refs(ctx, node),
        (Language::Ruby, "call") => emit_ruby_require_refs(ctx, node),
        _ => {}
    }
}
