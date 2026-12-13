use resolve_store_results::add_stats;
use resolve_store_results::ChunkOut;
use resolve_driver::ReferenceResolver;
use ::shared_model::UnresolvedReference;

const TICK_EVERY: usize = 64;

pub(crate) fn resolve_chunk(
    resolver: &ReferenceResolver<'_>,
    refs: &[UnresolvedReference],
    tick: &mut dyn FnMut(usize),
) -> ChunkOut {
    let mut out = ChunkOut::default();
    for slice in refs.chunks(TICK_EVERY) {
        let part = resolver.resolve_all(slice);
        out.resolved.extend(part.resolved);
        out.unresolved.extend(part.unresolved);
        add_stats(&mut out.stats, &part.stats);
        tick(slice.len());
    }
    out.edges = resolver.create_edges(&out.resolved);
    out.type_member_edges = resolver.unresolved_type_member_edges(&out.unresolved);
    out.type_member_edges
        .extend(resolver.type_qualified_call_edges(&out.resolved));
    out
}
