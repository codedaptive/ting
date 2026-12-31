use std::time::{Duration, Instant};

use super::resend_once::ResendOnce;
use super::{target, ClientState};
use ::watch_sync::WatchSyncError;

impl ResendOnce {
    pub(super) fn give_up(&mut self, state: &ClientState, generation: u64, up_wait: Duration, now: Instant) -> Option<WatchSyncError> {
        if state.child.as_ref().map(|child| child.generation) == Some(generation) {
            return None;
        }
        let lost_at = *self.lost_at.get_or_insert(now);
        let next = target(state).is_some();
        if self.resent || (!next && now.saturating_duration_since(lost_at) >= up_wait) {
            return Some(WatchSyncError::Failed(self.lost.clone()));
        }
        if next {
            self.resent = true;
        }
        None
    }
}
