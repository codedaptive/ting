// codechi:test zit
use std::sync::mpsc;
use std::sync::Arc;

use super::shared_status::SharedStatus;
use super::FileWatcher;

#[test]
fn reports_the_reason_the_thread_recorded() {
    let shared = Arc::new(SharedStatus::default());
    let (messages, _) = mpsc::channel();
    let watcher = FileWatcher { messages, worker: None, shared: shared.clone() };
    assert_eq!(watcher.degraded_reason(), None);
    *shared.degraded.lock().unwrap() = Some("OS watch/file limit exhausted".into());
    assert_eq!(watcher.degraded_reason().as_deref(), Some("OS watch/file limit exhausted"));
}
