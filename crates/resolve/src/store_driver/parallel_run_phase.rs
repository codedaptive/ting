use std::ops::ControlFlow;

use super::parallel_run::ParallelRun;
use ::store::StoreError;

impl ParallelRun<'_, '_> {
    pub(super) fn run_phase(
        &mut self,
        dependents: bool,
        batch_size: usize,
    ) -> Result<ControlFlow<()>, StoreError> {
        let limit = batch_size.max(1);
        let mut after = 0;
        let mut ahead = None;
        loop {
            let (batch, begun) = match ahead.take() {
                Some(next) => next,
                None => (self.store.pending_references_after(after, limit, Some(!dependents))?, None),
            };
            let Some(last) = batch.last().and_then(|r| r.row_id) else {
                break;
            };
            after = last;
            match self.run_batch(dependents, &batch, begun, last, limit)? {
                ControlFlow::Continue(next) => ahead = next,
                ControlFlow::Break(()) => return Ok(ControlFlow::Break(())),
            }
        }
        Ok(ControlFlow::Continue(()))
    }
}
