use ::builder::{MaintenanceReport, MaintenanceStep, StepOutcome};
use ::shared::test_support::TempDir;
use ::watch_sync::WatchSyncError;
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_maintenance::maintenance::{
    append_window_record, LastCall, MaintenanceClock, MaintenanceWindow, WindowRecord,
};
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

pub(super) const MIN: u64 = 60_000;
pub(super) const DAY: u64 = 24 * 60 * MIN;

pub(super) enum Answer {
    Report(MaintenanceReport),
    Error,
    None,
}
pub(super) struct FakeBuilder {
    pub(super) calls: AtomicUsize,
    pub(super) answer: Answer,
}
impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn run_maintenance(&self) -> Option<Result<MaintenanceReport, WatchSyncError>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match &self.answer {
            Answer::Report(report) => Some(Ok(report.clone())),
            Answer::Error => Some(Err(WatchSyncError::Failed("builder failed".into()))),
            Answer::None => None,
        }
    }
}
pub(super) fn report() -> MaintenanceReport {
    MaintenanceReport {
        steps: vec![
            MaintenanceStep { step: "first".into(), root: None, outcome: StepOutcome::Done("ok".into()) },
            MaintenanceStep { step: "second".into(), root: None, outcome: StepOutcome::Failed("bad".into()) },
            MaintenanceStep {
                step: "third".into(),
                root: None,
                outcome: StepOutcome::NotAvailable("later".into()),
            },
            MaintenanceStep { step: "fourth".into(), root: None, outcome: StepOutcome::Done("done".into()) },
        ],
    }
}
pub(super) fn clock(now: &Arc<AtomicU64>) -> MaintenanceClock {
    let now = now.clone();
    Arc::new(move || now.load(Ordering::SeqCst))
}
pub(super) fn seed(dir: &Path, finish: u64) {
    append_window_record(
        dir,
        &WindowRecord { started_at: finish, finished_at: finish, steps: vec![], error: None },
    )
    .unwrap();
}
pub(super) fn builder(answer: Answer) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { calls: AtomicUsize::new(0), answer })
}

#[test]
fn recent_touch_defers_due_work_until_thirty_minutes_after_touch() {
    let dir = TempDir::new("maintenance-idle");
    seed(&dir.path, DAY);
    let now = Arc::new(AtomicU64::new(2 * DAY));
    let last = Arc::new(LastCall::new(2 * DAY - 30 * MIN));
    let fake = builder(Answer::Report(report()));
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), last.clone());
    last.touch(2 * DAY - 10 * MIN);
    assert!(window.poll().is_none());
    now.store(2 * DAY + 20 * MIN - 1, Ordering::SeqCst);
    assert!(window.poll().is_none());
    now.store(2 * DAY + 20 * MIN, Ordering::SeqCst);
    assert!(window.poll().is_some());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn activity_cannot_defer_maintenance_past_a_day_after_it_is_due() {
    for previous in [None, Some(DAY)] {
        let dir = TempDir::new("maintenance-cap");
        if let Some(finished) = previous {
            seed(&dir.path, finished);
        }
        let due = previous.unwrap_or(0) + DAY;
        let now = Arc::new(AtomicU64::new(due));
        let last = Arc::new(LastCall::new(due));
        let fake = builder(Answer::Report(report()));
        let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), last.clone());
        for minute in (0..24 * 60).step_by(10) {
            let t = due + minute * MIN;
            now.store(t, Ordering::SeqCst);
            last.touch(t);
            assert!(window.poll().is_none());
        }
        now.store(due + DAY, Ordering::SeqCst);
        last.touch(due + DAY);
        assert!(window.poll().is_some());
        assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
    }
}
