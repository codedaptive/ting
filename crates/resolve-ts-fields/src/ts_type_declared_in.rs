//! `ts_type_declared_in`: the class or interface of a name that a file declares.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// The first class or interface named `name` among `file`'s nodes, in index order (fork `tsTypeDeclaredIn`,
/// `name-matcher.ts:30512-30515`).
pub(crate) fn ts_type_declared_in(file: &str, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.name == name && matches!(n.kind, NodeKind::Class | NodeKind::Interface))
}
