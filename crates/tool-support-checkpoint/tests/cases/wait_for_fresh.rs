use server_core::protocol::FreshSyncError;
use std::cell::{Cell, RefCell};
use std::time::Duration;
use tool_support_checkpoint::{wait_for_fresh, FreshWait};

#[test]
fn without_a_sync_handle_only_measured_zero_is_fresh() {
    for pending in [None, Some(0), Some(3)] {
        let result = wait_for_fresh(&mut || pending, None, 100, 10, &|| 7, &mut |_| panic!("unexpected sleep"));
        assert_eq!(result.pending, pending);
        assert_eq!(
            result.sync_error.as_deref(),
            (pending != Some(0)).then_some("this session holds the index read-only")
        );
        assert!(!result.timed_out);
    }
}
#[test]
fn sync_then_zero_is_fresh_and_records_elapsed_time() {
    let time = Cell::new(100);
    let calls = Cell::new(0);
    let mut measure = || if calls.get() == 0 { Some(2) } else { Some(0) };
    let mut sync = |_: Duration| {
        calls.set(calls.get() + 1);
        time.set(117);
        Ok(2)
    };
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
        if calls.get() == 1 {
            Err(FreshSyncError::LockContended("held".into()))
        } else {
            Ok(1)
        }
    };
    let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 20, &|| time.get(), &mut |ms| {
        sleeps.borrow_mut().push(ms);
        time.set(time.get() + ms);
    });
    assert_eq!(calls.get(), 2);
    assert_eq!(*sleeps.borrow(), vec![20]);
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 20, timed_out: false, sync_error: None });
}

#[test]
fn failed_sync_reports_its_message_without_timeout() {
    for (message, expected) in [("boom", "boom"), ("", "sync failed")] {
        let mut sync = |_: Duration| Err(FreshSyncError::Failed(message.into()));
        let result = wait_for_fresh(&mut || Some(3), Some(&mut sync), 100, 10, &|| 0, &mut |_| panic!("sleep"));
        assert_eq!(
            result,
            FreshWait { pending: Some(3), waited_ms: 0, timed_out: false, sync_error: Some(expected.into()) }
        );
    }
}

#[test]
fn no_builder_reports_read_only_unless_remeasurement_is_fresh() {
    for (second, expected) in [(Some(3), Some("this session holds the index read-only")), (Some(0), None)] {
        let calls = Cell::new(0);
        let mut measure = || {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                Some(3)
            } else {
                second
            }
        };
        let mut sync = |_: Duration| Err(FreshSyncError::NoBuilder);
        let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 10, &|| 0, &mut |_| panic!("sleep"));
        assert_eq!(result.pending, second);
        assert_eq!(result.sync_error.as_deref(), expected);
        assert!(!result.timed_out);
    }
}

#[path = "wait_for_fresh_deadline.rs"]
mod deadline;
