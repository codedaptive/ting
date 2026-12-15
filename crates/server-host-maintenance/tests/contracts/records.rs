use super::window::{job, builder, clock, report, Answer, DAY, MIN};
use server_host_maintenance::maintenance::{
    last_window_record, LastCall, MaintenanceWindow, MAINTENANCE_RECORD_FILE,
};
use shared::test_support::TempDir;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[test]
fn report_steps_are_recorded_and_restart_waits_a_day_from_finish() {
    let dir = TempDir::new("maintenance-restart");
    let now = Arc::new(AtomicU64::new(DAY));
    let fake = builder(Answer::Report(report()));
    let last = Arc::new(LastCall::new(DAY - 30 * MIN));
    let window = MaintenanceWindow::new(&dir.path, job(fake.clone()), clock(&now), last.clone());
    let record = window.poll().unwrap();
    assert_eq!((record.started_at, record.finished_at), (DAY, DAY));
    assert_eq!(record.steps, report().steps);
    assert!(record.error.is_none());
    assert_eq!(last_window_record(&dir.path).unwrap().steps, report().steps);
    assert!(dir.join(MAINTENANCE_RECORD_FILE).exists());
    let restart = MaintenanceWindow::new(&dir.path, job(fake.clone()), clock(&now), last);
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
    let window =
        MaintenanceWindow::new(&dir.path, job(fake.clone()), clock(&now), Arc::new(LastCall::new(DAY - 30 * MIN)));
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
    let window =
        MaintenanceWindow::new(&missing, job(fake.clone()), clock(&now), Arc::new(LastCall::new(DAY - 30 * MIN)));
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
    let window =
        MaintenanceWindow::new(&dir.path, job(fake.clone()), clock(&now), Arc::new(LastCall::new(DAY - 30 * MIN)));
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
