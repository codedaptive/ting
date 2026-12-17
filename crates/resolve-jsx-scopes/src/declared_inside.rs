//! `declared_inside`: what a tag renders when its parent binds the name itself (4fdda779
//! callback-synthesizer.ts:2286-2297).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

use resolve_jsx_candidates::is_jsx_child_kind;

/// A component `parent` declares in its own lines under `name` (`const Row = ({ row }) => <tr />` in a table's
/// body): `child` when it is one, else the first such node; `None` when there is none. Any other local is no node,
/// and a same-named component elsewhere is only a guess at what it holds.
pub fn declared_inside(
    ctx: &dyn ResolutionContext,
    name: &str,
    parent: &Node,
    child: Node,
) -> Option<Node> {
    let inside = |n: &Node| {
        n.id != parent.id
            && n.file_path == parent.file_path
            && n.start_line >= parent.start_line
            && n.start_line <= parent.end_line
    };
    if inside(&child) {
        return Some(child);
    }
    ctx.get_nodes_by_name(name)
        .into_iter()
        .find(|n| is_jsx_child_kind(n.kind) && inside(n))
}
