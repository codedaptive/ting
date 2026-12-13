//! The innermost class, struct, enum or protocol in a file spanning the given lines, optionally of one name.

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::shared_model::NodeKind;

pub(crate) fn enclosing_type(
    file: &str,
    start: u32,
    end: u32,
    name: Option<&str>,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .filter(|node| {
            matches!(
                node.kind,
                NodeKind::Class | NodeKind::Struct | NodeKind::Enum | NodeKind::Protocol
            ) && node.start_line <= start
                && node.end_line >= end
                && name.is_none_or(|name| node.name == name)
        })
        .max_by_key(|node| node.start_line)
}
