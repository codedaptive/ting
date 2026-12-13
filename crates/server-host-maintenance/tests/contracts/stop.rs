use super::window::{clock, report, seed, DAY, MIN};
use ::builder::MaintenanceReport;
use ::shared::test_support::TempDir;
use ::watch_sync::WatchSyncError;
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_maintenance::maintenance::{
    LastCall, MaintenanceTimer, MaintenanceWindow, MAINTENANCE_RECORD_FILE,
};
use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

struct BlockingBuilder {
    entered: mpsc::Sender<()>,
    release: Mutex<mpsc::Receiver<()>>,
    dropped: mpsc::Sender<()>,
}
impl ProjectBuilder for BlockingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn run_maintenance(&self) -> Option<Result<MaintenanceReport, WatchSyncError>> {
        self.entered.send(()).unwrap();
        let _ = self.release.lock().unwrap().recv();
        Some(Ok(report()))
    }
}
impl Drop for BlockingBuilder {
    fn drop(&mut self) {
        let _ = self.dropped.send(());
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
    let fake =
        Arc::new(BlockingBuilder { entered: entered_tx, release: Mutex::new(release_rx), dropped: dropped_tx });
    let window = MaintenanceWindow::new(&dir.path, fake, clock(&now), Arc::new(LastCall::new(start)));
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
