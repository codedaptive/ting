// codechi:test zit
use super::status_builder_reads::status_builder_reads as read_builder;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_core::deadline::Deadline;
use server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;
use std::sync::Arc;

struct Builder;

impl ProjectBuilder for Builder {
    fn layer_state_in(&self, _: &Path, _: Option<&str>) -> Option<LayerState> {
        Some(LayerState::Running)
    }

    fn queue_place_in(&self, _: &Path, _: Option<&str>) -> Option<QueuePlace> {
        Some(QueuePlace::Queued { jobs_ahead: 2 })
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn status_builder_reads() {
    let deadline = Deadline::unbounded();
    let root = Path::new("/repo");
    assert_eq!(read_builder(None, root, None, &deadline), (None, None, vec![]));
    assert_eq!(
        read_builder(Some(Arc::new(Builder)), root, None, &deadline),
        (Some(LayerState::Running), Some(QueuePlace::Queued { jobs_ahead: 2 }), vec![])
    );
}
