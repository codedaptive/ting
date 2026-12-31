use std::ops::ControlFlow;

use super::parallel_chunks::ChunkOut;
use super::persist_resolved::persist_resolved;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::shared::UnresolvedReference;
use ::store::Store;
use ::store::StoreError;

pub(super) fn persist_batch(
    store: &Store,
    ctx: &StoreContext<'_>,
    resolver: &ReferenceResolver<'_>,
    batch: &[UnresolvedReference],
    out: &mut StoreResolution,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<ControlFlow<(), Vec<String>>, StoreError> {
    let base = out.stats.total;
    let ControlFlow::Continue(result) =
        resolver.resolve_all_with_progress(batch, &mut |n| progress(base + n))
    else {
        return ctx.take_error().map_or(Ok(ControlFlow::Break(())), Err);
    };
    let resolved = ChunkOut {
        edges: resolver.create_edges(&result.resolved),
        type_member_edges: {
            let mut edges = resolver.unresolved_type_member_edges(&result.unresolved);
            edges.extend(resolver.type_qualified_call_edges(&result.resolved));
            edges
        },
        resolved: result.resolved,
        unresolved: result.unresolved,
        stats: result.stats,
    };
    if let Some(err) = ctx.take_error() {
        return Err(err);
    }
    let ids = persist_resolved(store, batch, resolved, out)?;
    ctx.forget_supertypes(ids.iter().map(String::as_str));
    Ok(ControlFlow::Continue(ids))
}
