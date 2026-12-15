use super::*;

#[test]
fn notifying_sinks() {
    let db = Path::new("index.db");
    let mut notify = NotifyingSink {
        handshake: Arc::new((Mutex::new((false, true)), Condvar::new())),
        saw_release: false,
        calls: RecordingSearchSink::default(),
    };
    search_sink_api::contracts::check(&mut notify, db, false, false, &mut || {});
    assert!(notify.saw_release);
    let progress = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
    let mut waiter = SinkProgressWaiter {
        progress: Arc::clone(&progress),
        every_wait_met: false,
        calls: RecordingSearchSink::default(),
    };
    search_sink_api::contracts::check(&mut waiter, db, false, false, &mut || {
        progress.0.lock().unwrap().push(IndexProgress {
            phase: IndexPhase::Storing, current: 0, total: 0, current_file: None,
        });
    });
    assert!(waiter.every_wait_met);
}
