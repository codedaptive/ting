// codechi:test zit
use super::status_builder_reads::status_builder_reads as read_builder;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_core::deadline::{Clock, Deadline};
use server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

struct WallClock;
impl Clock for WallClock { fn now(&self) -> Instant { Instant::now() } }

struct Builder { late: bool, gate: Mutex<mpsc::Receiver<()>> }
impl ProjectBuilder for Builder {
    fn layer_state_in(&self, _: &Path, _: Option<&str>) -> Option<LayerState> {
        if self.late { let _ = self.gate.lock().unwrap().recv_timeout(Duration::from_secs(30)); }
        Some(LayerState::Running)
    }
    fn queue_place_in(&self, _: &Path, _: Option<&str>) -> Option<QueuePlace> { Some(QueuePlace::Queued { jobs_ahead: 2 }) }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::default() }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn status_builder_reads() {
    for (late, expected_layer, missing) in [
        (false, Some(LayerState::Running), vec![]),
        (true, None, vec!["layerBuild"]),
    ] {
        let (tx, rx) = mpsc::channel();
        let builder = Arc::new(Builder { late, gate: Mutex::new(rx) });
        let deadline = Deadline::after(Arc::new(WallClock), Duration::from_millis(50));
        let (layer, queue, unread) = read_builder(Some(builder), Path::new("/repo"), None, &deadline);
        assert_eq!(layer, expected_layer, "late={late}");
        assert_eq!(queue, Some(QueuePlace::Queued { jobs_ahead: 2 }), "late={late}");
        assert_eq!(unread, missing, "late={late}");
        drop(tx);
    }
    let result = read_builder(None, Path::new("/repo"), None, &Deadline::unbounded());
    assert_eq!(result, (None, None, vec![]));
}
