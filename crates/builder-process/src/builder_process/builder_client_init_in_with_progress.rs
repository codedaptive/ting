use super::{BuildEvent, BuilderClient};
use ::builder::InitAnswer;
use ::index::IndexProgress;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn init_in_with_progress(
        &self,
        root: &str,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Result<InitAnswer, WatchSyncError> {
        self.init_in_with_events(root, folder, &mut |event| {
            if let BuildEvent::Progress(report) = event {
                progress(report);
            }
        })
    }
}
