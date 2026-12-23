use std::time::Instant;

use super::BuilderClient;
use ::builder::QueuePlace;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn queue_place_by(
        &self,
        root: &str,
        folder: Option<&str>,
        deadline: Instant,
    ) -> Result<QueuePlace, WatchSyncError> {
        self.queue_place_asked(root, folder, false, deadline.saturating_duration_since(Instant::now()))
    }
}
