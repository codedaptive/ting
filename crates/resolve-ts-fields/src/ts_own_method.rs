//! `ts_own_method`: the method a TS/JS class or interface declares itself under a name.

use resolve_ts_declarations::is_ts_class_member;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// The first method named `name` among the nodes of `cls`'s file that are `cls`'s own members (`is_ts_class_member`;
/// fork `tsMethodUpChain`'s own-member step, `name-matcher.ts:30600-30604`). None when there is none; in
/// `ts_method_up_chain` a property or field of that name then ends the search with no method and the chain reported
/// incomplete, and it walks the supertypes only when no such property exists.
pub(crate) fn ts_own_method(cls: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(&cls.file_path)
        .into_iter()
        .find(|n| n.kind == NodeKind::Method && n.name == name && is_ts_class_member(n, cls))
}
