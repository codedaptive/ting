//! `declared_value`: the module-level value a file declares under a name (4fdda779 frameworks/react.ts:728-732).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Node, NodeKind};

/// The first `const`, `let` or `var` node in `file_path` named `name` whose qualified name is the name alone (a
/// module-level binding).
pub(crate) fn declared_value(
    name: &str,
    file_path: &str,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    ctx.get_nodes_in_file(file_path).into_iter().find(|n| {
        n.name == name
            && matches!(n.kind, NodeKind::Constant | NodeKind::Variable)
            && n.qualified_name == name
    })
}
