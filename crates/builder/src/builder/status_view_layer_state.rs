use super::hold_key::HoldKey;
use super::status_view::StatusView;
use super::LayerState;
use crate::{JobKind, QueuedJob};

impl StatusView {
    pub(super) fn layer_state(&self, key: &HoldKey) -> Option<LayerState> {
        let opens = |job: &QueuedJob| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        };
        if self.queue.running.iter().any(|job| {
            opens(job) && !::shared::stop_requested(self.cancellations.get(&job.id).map(AsRef::as_ref))
        }) {
            return Some(LayerState::Running);
        }
        if let Some(message) = self.failures.get(key) {
            return Some(LayerState::Failed { message: message.clone() });
        }
        (self.queue.waiting.iter().any(opens) || self.owed.contains(key)).then_some(LayerState::Queued)
    }
}
