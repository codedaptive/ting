//! Land a page route's reference on its own file's component (fork 4fdda779
//! src/resolution/frameworks/page-component.ts:37-44). Only the same file's component counts: every `index.astro` is a
//! component named `index`, so a same-named one elsewhere is never the page.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, NodeKind, ReferenceKind};

/// The fork's confidence (page-component.ts:43): the target is pinned to the reference's own file.
const PAGE_CONFIDENCE: f64 = 0.95;

/// A `calls` reference from a route of its own file to that file's component of the same name, or `None` when the
/// reference is not one.
pub(crate) fn resolve_page_component(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !r.from_node_id.starts_with(&format!("route:{}:", r.file_path))
    {
        return None;
    }
    ctx.get_nodes_in_file(&r.file_path)
        .into_iter()
        .find(|node| node.kind == NodeKind::Component && node.name == r.reference_name)
        .map(|component| ResolvedRef::new(r, &component.id, PAGE_CONFIDENCE, ResolvedBy::Framework))
}
