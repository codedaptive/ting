// codechi:test zit
use super::status_builder_reads::status_builder_reads as read_builder;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_core::deadline::Deadline;
use server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Builder {
    layer: OnceLock<Instant>,
    queue: OnceLock<Instant>,
}

impl ProjectBuilder for Builder {
    fn layer_state_in(&self, _: &Path, _: Option<&str>) -> Option<LayerState> {
        Some(LayerState::Running)
    }

    fn queue_place_in(&self, _: &Path, _: Option<&str>) -> Option<QueuePlace> {
        Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 })
    }

    fn layer_state_by(&self, _: &Path, _: Option<&str>, by: Instant) -> Option<LayerState> {
        self.layer.set(by).unwrap();
        None
    }

    fn queue_place_by(&self, _: &Path, _: Option<&str>, by: Instant) -> Option<QueuePlace> {
        self.queue.set(by).unwrap();
        None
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
        read_builder(Some(Arc::new(Builder::default())), root, None, &deadline),
        (Some(LayerState::Running), Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), vec![])
    );
}

#[test]
fn status_builder_reads_share_call_deadline() {
    let builder = Arc::new(Builder::default());
    let deadline = Deadline::after(Arc::new(super::system_clock::SystemClock), Duration::from_secs(5));
    read_builder(Some(builder.clone()), Path::new("/repo"), None, &deadline);
    let expected = deadline.at().unwrap();
    assert_eq!(builder.layer.get(), Some(&expected));
    assert_eq!(builder.queue.get(), Some(&expected));
}
