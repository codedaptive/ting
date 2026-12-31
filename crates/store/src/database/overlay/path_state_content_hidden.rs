use shared::FileRecord;

use super::path_state::PathState;

impl PathState {
    pub(super) fn content_hidden(&self, base: Option<&FileRecord>) -> bool {
        self.tombstoned || self.record.as_ref().is_some_and(|file| {
            self.has_nodes || base.is_none_or(|held| held.content_hash != file.content_hash)
        })
    }
}
