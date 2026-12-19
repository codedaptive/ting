use super::is_manual_mock_path;
use ::resolve_base::context::ResolutionContext;
use ::shared::{is_test_path, Edge};

pub(crate) fn keeps_mock_edge(ctx: &dyn ResolutionContext, edge: &Edge) -> bool {
    let Some(target) = ctx.get_node_by_id(&edge.target) else {
        return true;
    };
    !is_manual_mock_path(&target.file_path)
        || !ctx.is_indexed_file(&target.file_path)
        || ctx.get_node_by_id(&edge.source).is_none_or(|node| is_test_path(&node.file_path))
}
