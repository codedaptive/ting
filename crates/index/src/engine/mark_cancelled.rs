use crate::SyncResult;

impl SyncResult {
    pub(crate) fn mark_cancelled(&mut self) {
        self.cancelled = true;
        self.extraction.cancelled = true;
        self.success = false;
        self.extraction.success = false;
    }
}
