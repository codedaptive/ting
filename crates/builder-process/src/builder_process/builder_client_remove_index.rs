use super::BuilderClient;
use ::builder::RemoveAnswer;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn remove_index(&self, root: &str) -> Result<RemoveAnswer, WatchSyncError> {
        self.remove_index_answer_in(root, None)
    }
}
