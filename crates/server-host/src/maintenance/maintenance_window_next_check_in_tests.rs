// codechi:test rit
use super::{LastCall, MaintenanceWindow};
use super::maintenance_window_poll_tests::{builder, clock, report, seed, Answer, DAY, MIN};
use ::shared::test_support::TempDir;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[test]
fn next_check_tracks_due_then_quiet_and_zero_at_the_boundary() {
    let dir = TempDir::new("maintenance-next-due");
    seed(&dir.path, DAY);
    let now = Arc::new(AtomicU64::new(2 * DAY - 10 * MIN));
    let last = Arc::new(LastCall::new(2 * DAY - 10 * MIN));
    let window = MaintenanceWindow::new(&dir.path, builder(Answer::Report(report())), clock(&now), last);
    assert_eq!(window.next_check_in(), Some(10 * MIN));
    now.store(2 * DAY, Ordering::SeqCst);
    assert_eq!(window.next_check_in(), Some(20 * MIN));
    now.store(2 * DAY + 20 * MIN - 1, Ordering::SeqCst);
    assert_eq!(window.next_check_in(), Some(1));
    now.store(2 * DAY + 20 * MIN, Ordering::SeqCst);
    assert_eq!(window.next_check_in(), Some(0));
}

#[test]
fn next_check_is_cap_when_cap_precedes_quiet() {
    let dir = TempDir::new("maintenance-next-cap");
    seed(&dir.path, DAY);
    let now = Arc::new(AtomicU64::new(3 * DAY - 5 * MIN));
    let last = Arc::new(LastCall::new(3 * DAY - 5 * MIN));
    let window = MaintenanceWindow::new(&dir.path, builder(Answer::Report(report())), clock(&now), last);
    assert_eq!(window.next_check_in(), Some(5 * MIN));
    now.store(3 * DAY, Ordering::SeqCst);
    assert_eq!(window.next_check_in(), Some(0));
}

#[test]
fn no_record_next_check_uses_start_plus_day_as_cap() {
    let dir = TempDir::new("maintenance-next-first-cap");
    let now = Arc::new(AtomicU64::new(DAY));
    let last = Arc::new(LastCall::new(DAY));
    let window = MaintenanceWindow::new(&dir.path, builder(Answer::Report(report())), clock(&now), last.clone());
    assert_eq!(window.next_check_in(), Some(30 * MIN));
    now.store(2 * DAY - MIN, Ordering::SeqCst);
    last.touch(2 * DAY - MIN);
    assert_eq!(window.next_check_in(), Some(MIN));
}
