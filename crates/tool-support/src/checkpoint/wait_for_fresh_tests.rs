// codechi:test rit
use super::{wait_for_fresh, FreshWait};
use ::server_core::protocol::FreshSyncError;
use std::cell::{Cell, RefCell};
use std::time::Duration;

#[test]
fn no_handle_and_nothing_pending_is_fresh() {
    let result = wait_for_fresh(&mut || Some(0), None, 100, 10, &|| 7, &mut |_| panic!("sleep"));
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 0, timed_out: false, sync_error: None });
}

#[test]
fn no_handle_with_pending_reports_read_only() {
    let result = wait_for_fresh(&mut || Some(3), None, 100, 10, &|| 7, &mut |_| panic!("sleep"));
    assert_eq!(result, FreshWait { pending: Some(3), waited_ms: 0, timed_out: false, sync_error: Some("this session holds the index read-only".into()) });
}

#[test]
fn sync_then_zero_is_fresh_and_records_elapsed_time() {
    let time = Cell::new(100);
    let calls = Cell::new(0);
    let mut measure = || if calls.get() == 0 { Some(2) } else { Some(0) };
    let mut sync = |_: Duration| { calls.set(calls.get() + 1); time.set(117); Ok(2) };
    let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 10, &|| time.get(), &mut |_| panic!("sleep"));
    assert_eq!(calls.get(), 1);
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 17, timed_out: false, sync_error: None });
}

#[test]
fn lock_contention_sleeps_one_poll_then_retries() {
    let time = Cell::new(0);
    let calls = Cell::new(0);
    let sleeps = RefCell::new(Vec::new());
    let mut measure = || if calls.get() < 2 { Some(2) } else { Some(0) };
    let mut sync = |_: Duration| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 { Err(FreshSyncError::LockContended("held".into())) } else { Ok(1) }
    };
    let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 20, &|| time.get(), &mut |ms| { sleeps.borrow_mut().push(ms); time.set(time.get() + ms); });
    assert_eq!(calls.get(), 2);
    assert_eq!(*sleeps.borrow(), vec![20]);
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 20, timed_out: false, sync_error: None });
}

#[test]
fn failed_sync_reports_its_message_without_timeout() {
    for (message, expected) in [("boom", "boom"), ("", "sync failed")] {
        let mut sync = |_: Duration| Err(FreshSyncError::Failed(message.into()));
        let result = wait_for_fresh(&mut || Some(3), Some(&mut sync), 100, 10, &|| 0, &mut |_| panic!("sleep"));
        assert_eq!(result, FreshWait { pending: Some(3), waited_ms: 0, timed_out: false, sync_error: Some(expected.into()) });
    }
}

#[test]
fn no_builder_reports_read_only_unless_remeasurement_is_fresh() {
    for (second, expected) in [(Some(3), Some("this session holds the index read-only")), (Some(0), None)] {
        let calls = Cell::new(0);
        let mut measure = || { calls.set(calls.get() + 1); if calls.get() == 1 { Some(3) } else { second } };
        let mut sync = |_: Duration| Err(FreshSyncError::NoBuilder);
        let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 10, &|| 0, &mut |_| panic!("sleep"));
        assert_eq!(result.pending, second);
        assert_eq!(result.sync_error.as_deref(), expected);
        assert!(!result.timed_out);
    }
}

#[test]
fn deadline_passed_inside_sync_wins_over_sync_error() {
    let time = Cell::new(5);
    let mut sync = |_: Duration| { time.set(105); Err(FreshSyncError::Failed("boom".into())) };
    let result = wait_for_fresh(&mut || Some(3), Some(&mut sync), 100, 10, &|| time.get(), &mut |_| panic!("sleep"));
    assert_eq!(result, FreshWait { pending: Some(3), waited_ms: 100, timed_out: true, sync_error: None });
}

#[test]
fn zero_timeout_does_not_sync_and_depends_on_pending() {
    for (pending, timed_out) in [(Some(0), false), (Some(2), true), (None, true)] {
        let mut sync = |_: Duration| -> Result<usize, FreshSyncError> { panic!("sync") };
        let result = wait_for_fresh(&mut || pending, Some(&mut sync), 0, 10, &|| 0, &mut |_| panic!("sleep"));
        assert_eq!(result, FreshWait { pending, waited_ms: 0, timed_out, sync_error: None });
    }
}

#[test]
fn sleep_is_clamped_to_time_left() {
    let time = Cell::new(0);
    let sleeps = RefCell::new(Vec::new());
    let mut sync = |_: Duration| { time.set(7); Ok(1) };
    let result = wait_for_fresh(&mut || Some(1), Some(&mut sync), 10, 25, &|| time.get(), &mut |ms| { sleeps.borrow_mut().push(ms); time.set(time.get() + ms); });
    assert_eq!(*sleeps.borrow(), vec![3]);
    assert_eq!(result, FreshWait { pending: Some(1), waited_ms: 10, timed_out: true, sync_error: None });
}

#[test]
fn unknown_pending_is_not_fresh_and_still_syncs() {
    let calls = Cell::new(0);
    let mut sync = |_: Duration| { calls.set(calls.get() + 1); Err(FreshSyncError::NoBuilder) };
    let result = wait_for_fresh(&mut || None, Some(&mut sync), 100, 10, &|| 0, &mut |_| panic!("sleep"));
    assert_eq!(calls.get(), 1);
    assert_eq!(result, FreshWait { pending: None, waited_ms: 0, timed_out: false, sync_error: Some("this session holds the index read-only".into()) });
}

#[test]
fn zut_sync_is_passed_deadline_minus_clock_at_that_call() {
    let reads = Cell::new(0);
    let calls = Cell::new(0);
    let durations = RefCell::new(Vec::new());
    let clock = || { reads.set(reads.get() + 1); if reads.get() == 1 { 100 } else { 120 } };
    let mut measure = || if calls.get() == 0 { Some(2) } else { Some(0) };
    let mut sync = |remaining: Duration| { durations.borrow_mut().push(remaining); calls.set(calls.get() + 1); Ok(1) };
    let result = wait_for_fresh(&mut measure, Some(&mut sync), 1000, 30, &clock, &mut |_| panic!("sleep"));
    assert_eq!(*durations.borrow(), vec![Duration::from_millis(980)]);
    assert_eq!(result.waited_ms, 20);
    assert!(!result.timed_out);
}

#[test]
fn zut_each_round_is_passed_the_time_left() {
    let time = Cell::new(0);
    let calls = Cell::new(0);
    let durations = RefCell::new(Vec::new());
    let mut measure = || if calls.get() < 2 { Some(2) } else { Some(0) };
    let mut sync = |remaining: Duration| {
        durations.borrow_mut().push(remaining);
        calls.set(calls.get() + 1);
        if calls.get() == 1 { Err(FreshSyncError::LockContended("held".into())) } else { Ok(1) }
    };
    let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 30, &|| time.get(), &mut |ms| time.set(time.get() + ms));
    assert_eq!(*durations.borrow(), vec![Duration::from_millis(100), Duration::from_millis(70)]);
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 30, timed_out: false, sync_error: None });
}

#[test]
fn zut_sync_answering_at_the_deadline_ends_timed_out() {
    let time = Cell::new(5);
    let mut sync = |_: Duration| { time.set(105); Ok(1) };
    let result = wait_for_fresh(&mut || Some(2), Some(&mut sync), 100, 10, &|| time.get(), &mut |_| panic!("sleep"));
    assert!(result.timed_out);
    assert_eq!(result.sync_error, None);
    assert_eq!(result.waited_ms, 100);
}

#[test]
fn zut_failed_sync_answering_after_the_deadline_is_timed_out_not_failed() {
    let time = Cell::new(5);
    let mut sync = |_: Duration| { time.set(106); Err(FreshSyncError::Failed("the index builder did not answer within N ms".into())) };
    let result = wait_for_fresh(&mut || Some(2), Some(&mut sync), 100, 10, &|| time.get(), &mut |_| panic!("sleep"));
    assert!(result.timed_out);
    assert_eq!(result.sync_error, None);
}
