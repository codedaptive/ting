//! `ParallelRun::persist_pooled`: one batch the pool resolved, written on this thread.

use resolve_store_results::ChunkOut;
use crate::parallel_run::ParallelRun;
use crate::persist_resolved::persist_resolved;
use resolve_resolver_pool::BatchInFlight;
use ::shared_model::UnresolvedReference;
use graph_data::GraphError;

impl ParallelRun<'_, '_> {
    /// Writes `resolved`, the pool's output for `batch`, with `persist_resolved` and gives the node ids whose
    /// supertype answers the writes changed, after telling the writer's context to forget them. `discarded`, the next
    /// batch's run begun ahead that read what these writes change, is then finished and its output dropped, so the
    /// pool holds no begun batch; a pool that fails on it is dropped for good, and the next batch is resolved here.
    ///
    /// Errors: a store error the writer's context kept, checked before anything is written, or `persist_resolved`'s.
    pub(crate) fn persist_pooled(
        &mut self,
        batch: &[UnresolvedReference],
        resolved: ChunkOut,
        discarded: Option<BatchInFlight>,
    ) -> Result<Vec<String>, GraphError> {
        if let Some(err) = self.ctx.errors.take() {
            return Err(err);
        }
        let ids = persist_resolved(self.store, batch, resolved, &mut self.out)?;
        self.ctx.forget_supertypes(ids.iter().map(String::as_str));
        if let (Some(pool), Some(run)) = (&self.pool, discarded) {
            if pool.finish_batch(run, &mut |_| {}).is_err() {
                self.pool = None;
            }
        }
        Ok(ids)
    }
}
