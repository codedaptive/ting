//! `SynthesisMarks for SyncRun`: a sync's synthesis check asked of its store.

use crate::sync_run::SyncRun;
use crate::synthesis_marks::SynthesisMarks;
use ::resolve::synthesis::file_opens_synthesis;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::store::StoreError;

impl SynthesisMarks for SyncRun<'_> {
    /// `file_opens_synthesis` on the run's store for `path` with `content`.
    fn opens(&self, path: &str, content: Option<&str>) -> Result<bool, StoreError> {
        file_opens_synthesis(self.store, path, content)
    }

    /// Sets `SYNTHESIS_PENDING_KEY` to `"1"` in the run's store, stamped `indexed_at`.
    fn mark(&self) -> Result<(), StoreError> {
        self.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", self.indexed_at)
    }
}
