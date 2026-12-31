use super::path_state::PathState;

impl PathState {
    pub(super) fn shadowed(&self) -> bool {
        self.tombstoned || self.record.is_some()
    }
}
