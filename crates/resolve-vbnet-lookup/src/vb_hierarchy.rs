//! `vb_hierarchy`: a VB.NET type and the project types it inherits.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::vb_ancestry::vb_ancestry;

/// `t` and the project types it inherits, nearest first: the nodes of `vb_ancestry` (fork `hierarchy`,
/// vbnet-receivers.ts:604-607).
pub fn vb_hierarchy(t: &Node, ctx: &dyn ResolutionContext) -> Vec<Node> {
    vb_ancestry(t, ctx).into_iter().map(|a| a.node).collect()
}
