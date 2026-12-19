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
    layer_ask: OnceLock<bool>,
    queue_ask: OnceLock<bool>,
    layer: OnceLock<Instant>,
    queue: OnceLock<Instant>,
}

impl ProjectBuilder for Builder {
    fn layer_state_in(&self, _: &Path, _: Option<&str>, ask: bool) -> Option<LayerState> {
        self.layer_ask.set(ask).unwrap();
        Some(LayerState::Running)
    }

    fn queue_place_in(&self, _: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.queue_ask.set(ask).unwrap();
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
    let builder = Arc::new(Builder::default());
    assert_eq!(
        read_builder(Some(builder.clone()), root, None, &deadline),
        (Some(LayerState::Running), Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), vec![])
    );
    assert_eq!(builder.layer_ask.get(), Some(&false));
    assert_eq!(builder.queue_ask.get(), Some(&false));
}

#[test]
fn status_builder_reads_share_call_deadline() {
    let builder = Arc::new(Builder::default());
    let deadline = Deadline::after(Arc::new(super::system_clock::SystemClock), Duration::from_secs(5));
    read_builder(Some(builder.clone()), Path::new("/repo"), None, &deadline);
    assert_eq!(builder.layer_ask.get(), None);
    assert_eq!(builder.queue_ask.get(), None);
    let expected = deadline.at().unwrap();
    assert_eq!(builder.layer.get(), Some(&expected));
    assert_eq!(builder.queue.get(), Some(&expected));
}
