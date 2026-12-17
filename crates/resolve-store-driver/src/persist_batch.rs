use resolve_store_results::ChunkOut;
use crate::persist_resolved::persist_resolved;
use resolve_store_results::StoreResolution;
use resolve_driver::ReferenceResolver;
use ::resolve_base_store::StoreContext;
use ::shared_model::UnresolvedReference;
use crate::ResolutionWriter;
use graph_data::GraphError;

pub(crate) fn persist_batch(
    store: &ResolutionWriter<'_>,
    ctx: &StoreContext<'_>,
    resolver: &ReferenceResolver<'_>,
    batch: &[UnresolvedReference],
    out: &mut StoreResolution,
    progress: &mut dyn FnMut(usize),
) -> Result<Vec<String>, GraphError> {
    let base = out.stats.total;
    let result = resolver.resolve_all_with_progress(batch, &mut |n| progress(base + n));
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
    if let Some(err) = ctx.errors.take() {
        return Err(err);
    }
    let ids = persist_resolved(store, batch, resolved, out)?;
    ctx.forget_supertypes(ids.iter().map(String::as_str));
    Ok(ids)
}
