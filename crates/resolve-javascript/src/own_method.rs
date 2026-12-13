//! `own_method`: a method a class itself declares under a name.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// The method `cls` itself declares under `name`, static or instance as `is_static` asks (fork `ownMethod`,
/// `js-super-calls.ts:128-139`): a `method` node of that qualified name in `cls`'s file and lines. Of a TypeScript
/// method's overload signatures and its body, the body, which comes last: the last by start line, then start column.
pub(crate) fn own_method(cls: &Node, name: &str, is_static: bool, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_by_qualified_name(&format!("{}::{name}", cls.qualified_name))
        .into_iter()
        .filter(|m| {
            m.kind == NodeKind::Method
                && m.file_path == cls.file_path
                && m.start_line >= cls.start_line
                && m.end_line <= cls.end_line
                && (m.is_static == Some(true)) == is_static
        })
        .max_by_key(|m| (m.start_line, m.start_column))
}
