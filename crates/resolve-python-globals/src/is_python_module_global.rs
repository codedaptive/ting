//! Whether a Python node is a module-scope variable.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

/// Whether `node` is a module-scope Python variable or constant, not a class attribute or a function local (fork
/// `isPythonModuleGlobal`, name-matcher.ts:551-556): no class, function or method of its file spans its start line.
pub(crate) fn is_python_module_global(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    node.language == Language::Python
        && matches!(node.kind, NodeKind::Variable | NodeKind::Constant)
        && !ctx.get_nodes_in_file(&node.file_path).iter().any(|n| {
            matches!(n.kind, NodeKind::Class | NodeKind::Function | NodeKind::Method)
                && n.start_line <= node.start_line
                && n.end_line >= node.start_line
        })
}
