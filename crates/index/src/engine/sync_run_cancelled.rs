use ::shared::stop_requested;
use super::sync_run::SyncRun;

impl SyncRun<'_> {
    pub(super) fn cancelled(&self) -> bool {
        stop_requested(self.cancel)
    }
}
