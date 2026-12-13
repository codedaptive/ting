//! `owned_chunks`: a batch cut into the chunks the pool's workers take.

use resolve_store_results::plan_chunks;
use ::shared_model::UnresolvedReference;

/// `batch` cut by `plan_chunks(batch, max)`, each chunk copied out in order, as the pool's workers own what they
/// resolve.
pub(crate) fn owned_chunks(batch: &[UnresolvedReference], max: usize) -> Vec<Vec<UnresolvedReference>> {
    plan_chunks(batch, max)
        .into_iter()
        .map(|range| batch[range].to_vec())
        .collect()
}
