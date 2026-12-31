// codechi:test rit
use super::{append_window_record, last_window_record, LastCall, MaintenanceClock, MaintenanceWindow, WindowRecord, MAINTENANCE_RECORD_FILE};
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::shared::test_support::TempDir;
use ::builder::{MaintenanceReport, MaintenanceStep, StepOutcome};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

pub(super) const MIN: u64 = 60_000;
pub(super) const DAY: u64 = 24 * 60 * MIN;

pub(super) enum Answer { Report(MaintenanceReport), Error, None }
pub(super) struct FakeBuilder {
    pub(super) calls: AtomicUsize,
    pub(super) answer: Answer,
}
impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::default() }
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
    MaintenanceReport { steps: vec![
        MaintenanceStep { step: "first".into(), root: None, outcome: StepOutcome::Done("ok".into()) },
        MaintenanceStep { step: "second".into(), root: None, outcome: StepOutcome::Failed("bad".into()) },
        MaintenanceStep { step: "third".into(), root: None, outcome: StepOutcome::NotAvailable("later".into()) },
        MaintenanceStep { step: "fourth".into(), root: None, outcome: StepOutcome::Done("done".into()) },
    ] }
}
pub(super) fn clock(now: &Arc<AtomicU64>) -> MaintenanceClock {
    let now = now.clone();
    Arc::new(move || now.load(Ordering::SeqCst))
}
pub(super) fn seed(dir: &Path, finish: u64) {
    append_window_record(dir, &WindowRecord { started_at: finish, finished_at: finish, steps: vec![], error: None }).unwrap();
}
pub(super) fn builder(answer: Answer) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { calls: AtomicUsize::new(0), answer })
}

#[test]
fn due_and_quiet_runs_once_then_waits_for_next_day() {
    let dir = TempDir::new("maintenance-due");
    seed(&dir.path, DAY);
    let now = Arc::new(AtomicU64::new(2 * DAY));
    let fake = builder(Answer::Report(report()));
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), Arc::new(LastCall::new(2 * DAY - 30 * MIN)));
    assert!(window.poll().is_some());
    assert!(window.poll().is_none());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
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
fn overdue_at_start_waits_for_quiet_but_forty_nine_hours_does_not() {
    for (hours, should_run) in [(30, false), (49, true)] {
        let dir = TempDir::new("maintenance-overdue");
        let start = 4 * DAY;
        seed(&dir.path, start - hours * 60 * MIN);
        let now = Arc::new(AtomicU64::new(start));
        let fake = builder(Answer::Report(report()));
        let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), Arc::new(LastCall::new(start)));
        assert_eq!(window.poll().is_some(), should_run);
        if !should_run {
            now.store(start + 30 * MIN, Ordering::SeqCst);
            assert!(window.poll().is_some());
        }
        assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn no_record_is_due_at_start_and_capped_one_day_later() {
    let dir = TempDir::new("maintenance-no-record");
    let start = DAY;
    let now = Arc::new(AtomicU64::new(start));
    let last = Arc::new(LastCall::new(start));
    let fake = builder(Answer::Report(report()));
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), last.clone());
    assert!(window.poll().is_none());
    now.store(start + DAY, Ordering::SeqCst);
    last.touch(start + DAY);
    assert!(window.poll().is_some());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn repeated_calls_cannot_defer_the_forty_eight_hour_cap() {
    let dir = TempDir::new("maintenance-cap-poll");
    seed(&dir.path, DAY);
    let now = Arc::new(AtomicU64::new(2 * DAY));
    let last = Arc::new(LastCall::new(2 * DAY));
    let fake = builder(Answer::Report(report()));
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), last.clone());
    for minute in (0..24 * 60).step_by(10) {
        let t = 2 * DAY + minute * MIN;
        now.store(t, Ordering::SeqCst);
        last.touch(t);
        assert!(window.poll().is_none());
    }
    now.store(3 * DAY, Ordering::SeqCst);
    last.touch(3 * DAY);
    assert!(window.poll().is_some());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn rit_report_steps_are_recorded_and_restart_waits_a_day_from_finish() {
    let dir = TempDir::new("maintenance-restart");
    let now = Arc::new(AtomicU64::new(DAY));
    let fake = builder(Answer::Report(report()));
    let last = Arc::new(LastCall::new(DAY - 30 * MIN));
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), last.clone());
    let record = window.poll().unwrap();
    assert_eq!((record.started_at, record.finished_at), (DAY, DAY));
    assert_eq!(record.steps, report().steps);
    assert!(record.error.is_none());
    assert_eq!(last_window_record(&dir.path).unwrap().steps, report().steps);
    assert!(dir.join(MAINTENANCE_RECORD_FILE).exists());
    let restart = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), last);
    now.store(2 * DAY - 1, Ordering::SeqCst);
    assert!(restart.poll().is_none());
    now.store(2 * DAY, Ordering::SeqCst);
    assert!(restart.poll().is_some());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
}

#[test]
fn builder_error_is_recorded_without_steps_and_counts_as_run() {
    let dir = TempDir::new("maintenance-error");
    let now = Arc::new(AtomicU64::new(DAY));
    let fake = builder(Answer::Error);
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), Arc::new(LastCall::new(DAY - 30 * MIN)));
    let record = window.poll().unwrap();
    assert!(record.steps.is_empty());
    assert_eq!(record.error.as_deref(), Some("builder failed"));
    let stored = last_window_record(&dir.path).unwrap();
    assert_eq!(stored.error, record.error);
    assert!(stored.steps.is_empty());
    assert!(window.poll().is_none());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn failed_record_write_still_advances_finish_in_memory() {
    let dir = TempDir::new("maintenance-write-failure");
    let missing = dir.join("not-a-directory");
    std::fs::write(&missing, "occupied").unwrap();
    let now = Arc::new(AtomicU64::new(DAY));
    let fake = builder(Answer::Report(report()));
    let window = MaintenanceWindow::new(&missing, fake.clone(), clock(&now), Arc::new(LastCall::new(DAY - 30 * MIN)));
    assert!(window.poll().is_some());
    assert!(window.poll().is_none());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
    assert!(!missing.join(MAINTENANCE_RECORD_FILE).exists());
}

#[test]
fn unavailable_builder_records_nothing_and_retries_no_sooner_than_quiet() {
    let dir = TempDir::new("maintenance-none");
    let now = Arc::new(AtomicU64::new(DAY));
    let fake = builder(Answer::None);
    let window = MaintenanceWindow::new(&dir.path, fake.clone(), clock(&now), Arc::new(LastCall::new(DAY - 30 * MIN)));
    assert!(window.poll().is_none());
    assert!(!dir.join(MAINTENANCE_RECORD_FILE).exists());
    assert_eq!(window.next_check_in(), Some(30 * MIN));
    now.store(DAY + 30 * MIN - 1, Ordering::SeqCst);
    assert!(window.poll().is_none());
    assert_eq!(window.next_check_in(), Some(1));
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
    now.store(DAY + 30 * MIN, Ordering::SeqCst);
    assert!(window.poll().is_none());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
}
