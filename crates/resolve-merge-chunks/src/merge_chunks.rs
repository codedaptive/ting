//! `merge_chunks`: the workers' chunk results joined into one.

use resolve_store_results::ChunkOut;
use resolve_store_results::add_stats;

/// Joins `chunks`, each tagged with its chunk index, in chunk order rather than arrival order (the fork's
/// `resolveBatch` concatenates its chunk promises in order): each of the four lists is concatenated on its own and
/// the stats are summed.
///
/// Concatenated per-chunk type-member edges equal one pass over the whole batch, except for a requeued reference's
/// repeat in another chunk (below), because that pass drops repeats keyed by from-node, target, line and column, and
/// no chunk boundary inside a run of one file's references separates two references at one from-node, line and
/// column (`plan_chunks`). A run boundary may be a chunk boundary; a batch is read in row-id order
/// (`Store::pending_references_after`) and extraction writes a file's references together, so they form one run and
/// a repeat that pass drops falls inside one chunk. A reference queued again later for its file can form a run of its
/// own (`plan_chunks`), and a repeat of it in another chunk is kept.
pub fn merge_chunks(mut chunks: Vec<(usize, ChunkOut)>) -> ChunkOut {
    chunks.sort_by_key(|(index, _)| *index);
    chunks.into_iter().fold(ChunkOut::default(), |mut merged, (_, chunk)| {
        merged.resolved.extend(chunk.resolved);
        merged.unresolved.extend(chunk.unresolved);
        merged.edges.extend(chunk.edges);
        merged.type_member_edges.extend(chunk.type_member_edges);
        add_stats(&mut merged.stats, &chunk.stats);
        merged
    })
}
