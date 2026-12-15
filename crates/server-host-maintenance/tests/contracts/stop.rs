use super::window::{job, clock, report, seed, DAY, MIN};
use server_builder_fake::RecordingBuilder;
use ::shared::test_support::TempDir;
use server_host_maintenance::maintenance::{
    LastCall, MaintenanceTimer, MaintenanceWindow, MAINTENANCE_RECORD_FILE,
};
use std::sync::atomic::AtomicU64;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

struct Dropped(mpsc::Sender<()>);

impl Drop for Dropped {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}

#[test]
fn stop_during_blocked_builder_returns_promptly_and_discards_result() {
    let dir = TempDir::new("maintenance-stop");
    let start = 4 * DAY;
    seed(&dir.path, start - 49 * 60 * MIN);
    let prior = std::fs::read(dir.join(MAINTENANCE_RECORD_FILE)).unwrap();
    let now = Arc::new(AtomicU64::new(start));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (dropped_tx, dropped_rx) = mpsc::channel();
    let mut fake = RecordingBuilder::default();
    let dropped = Dropped(dropped_tx);
    let release = Mutex::new(release_rx);
    fake.before_maintenance = Some(Box::new(move || {
        let _guard = &dropped;
        entered_tx.send(()).unwrap();
        let _ = release.lock().unwrap().recv();
    }));
    fake.maintenance = Some(Ok(report()));
    let fake = Arc::new(fake);
    let window = MaintenanceWindow::new(&dir.path, job(fake), clock(&now), Arc::new(LastCall::new(start)));
    let timer = MaintenanceTimer::start(window, Duration::from_secs(300));
    let bound = Duration::from_secs(2);
    entered_rx.recv_timeout(bound).unwrap();
    let (stopped_tx, stopped_rx) = mpsc::channel();
    std::thread::spawn(move || {
        timer.stop();
        timer.stop();
        drop(timer);
        stopped_tx.send(()).unwrap();
    });
    stopped_rx.recv_timeout(bound).unwrap();
    release_tx.send(()).unwrap();
    dropped_rx.recv_timeout(bound).unwrap();
    assert_eq!(std::fs::read(dir.join(MAINTENANCE_RECORD_FILE)).unwrap(), prior);
}
