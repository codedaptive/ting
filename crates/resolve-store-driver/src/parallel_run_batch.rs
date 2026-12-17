//! `ParallelRun::run_batch`: one batch resolved, on the pool or here, and written.

use crate::idle_every_batches::IDLE_EVERY_BATCHES;
use crate::may_pipeline::may_pipeline;
use crate::parallel_run::ParallelRun;
use resolve_resolver_pool::BatchInFlight;
use ::shared_model::UnresolvedReference;
use graph_data::GraphError;

impl ParallelRun<'_, '_> {
    /// Resolves `batch` (whose last row id is `last`) on the pool when it takes it and writes the outcome
    /// (`persist_pooled`), or else resolves and writes it here (`persist_sequential`). In the dependents phase a
    /// pooled batch is begun (`begin_pooled`; `begun` is the batch already begun there), then the next batch is read
    /// and, when delivered with at least `fan_out_from` references, begun behind it (`read_ahead`), and only then is
    /// this batch finished (`resolve_pooled`), so the workers go from one batch to the next instead of idling
    /// through this one's last chunks and the read (index.ts:2960-2990). The prerequisites phase reads nothing ahead.
    ///
    /// If this batch's output fails `may_pipeline` (it holds an extends or implements edge), the next batch's begun
    /// run read answers these writes change: it is finished after the writes and its output discarded, and the next
    /// batch is returned not begun, so the next `run_batch` begins it again after the pool has been told what to
    /// forget (the fork drops its ahead start, index.ts:2974-2979).
    ///
    /// After the writes, the node ids whose supertype answers they changed go to the writer's context (for a pooled
    /// batch; `persist_batch` does it for its own) and to every pool worker, every batch, and `progress` gets the
    /// run's count. Before that report the writer folds the WAL (`Store::fold_wal`), unless the live pool holds the
    /// batch read ahead begun. The batch read ahead, begun or not, is returned for `run_phase`.
    ///
    /// Errors: the store error of the read ahead, a store error the writer's context kept, checked before a pooled
    /// batch is written, the first store error of the writes, or the store error of the WAL fold; the batch's closing
    /// `progress` report is skipped then. The fold runs after the writes have committed, so a fold error leaves the
    /// batch written.
    pub(crate) fn run_batch(
        &mut self,
        dependents: bool,
        batch: &[UnresolvedReference],
        begun: Option<BatchInFlight>,
        last: i64,
        limit: usize,
    ) -> Result<Option<(Vec<UnresolvedReference>, Option<BatchInFlight>)>, GraphError> {
        let begun = if dependents { self.begin_pooled(batch, begun) } else { begun };
        let mut ahead = match begun {
            Some(_) => Some(self.read_ahead(last, limit)?),
            None => None,
        };
        let ids = match self.resolve_pooled(batch, begun) {
            Some(resolved) => {
                let discarded = ahead
                    .as_mut()
                    .filter(|_| !may_pipeline(dependents, &resolved))
                    .and_then(|(_, next)| next.take());
                self.persist_pooled(batch, resolved, discarded)?
            }
            None => self.persist_sequential(batch)?,
        };
        if let Some(pool) = &self.pool {
            pool.forget_supertypes(&ids);
            self.batches_since_idle = (self.batches_since_idle + 1) % IDLE_EVERY_BATCHES;
        }
        // The pool-idle boundary: this batch written and no later batch begun on the pool. It is reached here after
        // every batch but a dependents batch whose next batch was begun ahead on the live pool and kept: after a
        // sequential batch (one the pool failed on among them: the pool is dropped with its workers, and the next
        // `begin_pooled` drops the run `ahead` still holds), a prerequisites batch, a dependents batch whose next one
        // was not begun (too small, not delivered, the phase's end, or held back because this batch is the one in
        // every `IDLE_EVERY_BATCHES` that ends with the pool idle) and one whose ahead run was discarded (finished in
        // `persist_pooled`, begun again by the next `run_batch`). The counter above makes that cadence (the fork's
        // index.ts:2982, 3037), so even a run of kept ahead starts reaches the boundary at least every
        // `IDLE_EVERY_BATCHES` batches.
        // At the boundary the writer folds the WAL (`Store::fold_wal`), outside any write transaction: each persist
        // path has committed its transaction. It never folds while a live pool holds a begun ahead run. This is the
        // fork's WAL backstop (index.ts:3014-3025), except that the fork parks only when the WAL is past its hard or
        // file cap, where the fold here runs at every boundary. A fold error fails the run, as the fork's backstop
        // rejection does.
        // The pool's readers (`Store::open_reader`) hold no read transaction between calls, so they never pin the
        // WAL and the pool has no reader reopen; the fork recycles its workers' connections at this boundary for that
        // reason (resolver-pool.ts:387-422, index.ts:3027-3048).
        if self.pool.is_none() || !matches!(ahead, Some((_, Some(_)))) {
            (self.idle)()?;
        }
        (self.progress)(self.out.stats.total);
        Ok(ahead)
    }
}
