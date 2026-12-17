//! `ParallelRun::run_phase`: one phase's keyset walk.

use crate::parallel_run::ParallelRun;
use graph_data::GraphError;

impl ParallelRun<'_, '_> {
    /// Walks one phase's pending references, prerequisites (imports, extends, implements) when `dependents` is false
    /// and every other kind when true, as `drive_phases` does: the cursor starts at row id 0, each batch holds at
    /// most `batch_size` (at least 1) rows above it, and the phase ends on an empty batch or on one whose last row has
    /// no row id, which is not delivered. Each batch goes to `run_batch`; a batch it read ahead, in the dependents
    /// phase while the one before was still on the pool (and may have begun there behind it), is the next one, read
    /// no more.
    ///
    /// Errors: the first store error, after the batches before it were persisted and reported.
    pub(crate) fn run_phase(&mut self, dependents: bool, batch_size: usize) -> Result<(), GraphError> {
        let limit = batch_size.max(1);
        let mut after = 0;
        let mut ahead = None;
        loop {
            let (batch, begun) = match ahead.take() {
                Some(next) => next,
                None => (self.store.graph.pending_references_after(after, limit, Some(!dependents))?, None),
            };
            let Some(last) = batch.last().and_then(|r| r.row_id) else {
                break;
            };
            after = last;
            ahead = self.run_batch(dependents, &batch, begun, last, limit)?;
        }
        Ok(())
    }
}
