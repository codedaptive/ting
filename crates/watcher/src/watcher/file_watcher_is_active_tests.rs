// codechi:test zit
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::Arc;

use super::shared_status::SharedStatus;
use super::FileWatcher;

fn handle(shared: Arc<SharedStatus>) -> FileWatcher {
    let (messages, _) = mpsc::channel();
    FileWatcher { messages, worker: None, shared }
}

#[test]
fn running_and_not_degraded() {
    let shared = Arc::new(SharedStatus::default());
    let watcher = handle(shared.clone());
    assert!(!watcher.is_active());
    shared.running.store(true, Ordering::SeqCst);
    assert!(watcher.is_active());
    *shared.degraded.lock().unwrap() = Some("gone".into());
    assert!(!watcher.is_active());
}
