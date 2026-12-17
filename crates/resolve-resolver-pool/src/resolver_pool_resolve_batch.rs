//! `ResolverPool::resolve_batch`: one batch's chunks across the workers, merged in chunk order.

use resolve_store_results::ChunkOut;
use crate::pool_failed::PoolFailed;
use crate::resolver_pool::ResolverPool;
use ::shared_model::UnresolvedReference;

impl ResolverPool<'_> {
    /// Resolves `chunks` (chunk i has index i) and returns their outputs concatenated in index order, never arrival
    /// order (`merge_chunks`; the fork's in-order merge, resolver-pool.ts:331-367): `begin_batch`, then
    /// `finish_batch`, so its chunks are queued behind the chunks of a batch begun before it. Each idle worker takes
    /// the front queued chunk on its own. `tick(done)` runs on this thread with the references of this batch resolved
    /// so far, as the workers report them; never for an empty batch. Empty `chunks` give an empty output.
    ///
    /// Errors: `PoolFailed` once the pool has failed; a worker's `Failed` (its store error) or its `Exited` (it ended
    /// or panicked) fails the pool for good: this call and every later one is `PoolFailed`, and `forget_supertypes`
    /// does nothing (resolver-pool.ts:335; the fork drops a failed pool, resolution/index.ts:2881-2882). Outputs of
    /// chunks still being resolved are dropped unread.
    pub fn resolve_batch(
        &self,
        chunks: Vec<Vec<UnresolvedReference>>,
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, PoolFailed> {
        self.finish_batch(self.begin_batch(chunks)?, tick)
    }
}
