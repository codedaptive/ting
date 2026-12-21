use std::ops::ControlFlow;

use super::idle_every_batches::IDLE_EVERY_BATCHES;
use super::may_pipeline::may_pipeline;
use super::parallel_run::ParallelRun;
use super::resolver_pool::BatchInFlight;
use ::shared::UnresolvedReference;
use ::store::StoreError;

type Ahead = (Vec<UnresolvedReference>, Option<BatchInFlight>);

impl ParallelRun<'_, '_> {
    pub(super) fn run_batch(
        &mut self,
        dependents: bool,
        batch: &[UnresolvedReference],
        begun: Option<BatchInFlight>,
        last: i64,
        limit: usize,
    ) -> Result<ControlFlow<(), Option<Ahead>>, StoreError> {
        let begun = if dependents { self.begin_pooled(batch, begun) } else { begun };
        let mut ahead = match begun {
            Some(_) => Some(self.read_ahead(last, limit)?),
            None => None,
        };
        let persisted = match self.resolve_pooled(batch, begun) {
            Some(ControlFlow::Break(())) => ControlFlow::Break(()),
            Some(ControlFlow::Continue(resolved)) => {
                let discarded = ahead
                    .as_mut()
                    .filter(|_| !may_pipeline(dependents, &resolved))
                    .and_then(|(_, next)| next.take());
                let ids = self.persist_pooled(batch, resolved)?;
                self.discard_run(discarded);
                ControlFlow::Continue(ids)
            }
            None => self.persist_sequential(batch)?,
        };
        let ControlFlow::Continue(ids) = persisted else {
            drop(ahead);
            self.store.fold_wal()?;
            return Ok(ControlFlow::Break(()));
        };
        if let Some(pool) = &self.pool {
            pool.forget_supertypes(&ids);
            self.batches_since_idle = (self.batches_since_idle + 1) % IDLE_EVERY_BATCHES;
        }
        let busy = self.pool.is_some() && matches!(ahead, Some((_, Some(_))));
        if !busy {
            self.store.fold_wal()?;
        }
        if (self.progress)(self.out.stats.total).is_continue() {
            return Ok(ControlFlow::Continue(ahead));
        }
        if busy {
            self.discard_run(ahead.and_then(|(_, run)| run));
            self.store.fold_wal()?;
        }
        Ok(ControlFlow::Break(()))
    }

    fn discard_run(&mut self, discarded: Option<BatchInFlight>) {
        if let (Some(pool), Some(run)) = (&self.pool, discarded) {
            if pool.finish_batch(run, &mut |_| ControlFlow::Continue(())).is_err() {
                self.pool = None;
            }
        }
    }
}
