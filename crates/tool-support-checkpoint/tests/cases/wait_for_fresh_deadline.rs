use super::*;

#[test]
fn deadline_passed_inside_sync_wins_over_sync_error() {
    let time = Cell::new(5);
    let mut sync = |_: Duration| {
        time.set(105);
        Err(FreshSyncError::Failed("boom".into()))
    };
    let result =
        wait_for_fresh(&mut || Some(3), Some(&mut sync), 100, 10, &|| time.get(), &mut |_| panic!("sleep"));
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
    let mut sync = |_: Duration| {
        time.set(7);
        Ok(1)
    };
    let result = wait_for_fresh(&mut || Some(1), Some(&mut sync), 10, 25, &|| time.get(), &mut |ms| {
        sleeps.borrow_mut().push(ms);
        time.set(time.get() + ms);
    });
    assert_eq!(*sleeps.borrow(), vec![3]);
    assert_eq!(result, FreshWait { pending: Some(1), waited_ms: 10, timed_out: true, sync_error: None });
}

#[test]
fn unknown_pending_is_not_fresh_and_still_syncs() {
    let calls = Cell::new(0);
    let mut sync = |_: Duration| {
        calls.set(calls.get() + 1);
        Err(FreshSyncError::NoBuilder)
    };
    let result = wait_for_fresh(&mut || None, Some(&mut sync), 100, 10, &|| 0, &mut |_| panic!("sleep"));
    assert_eq!(calls.get(), 1);
    assert_eq!(
        result,
        FreshWait {
            pending: None,
            waited_ms: 0,
            timed_out: false,
            sync_error: Some("this session holds the index read-only".into())
        }
    );
}

#[test]
fn each_round_is_passed_the_time_left() {
    let time = Cell::new(0);
    let calls = Cell::new(0);
    let durations = RefCell::new(Vec::new());
    let mut measure = || if calls.get() < 2 { Some(2) } else { Some(0) };
    let mut sync = |remaining: Duration| {
        durations.borrow_mut().push(remaining);
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            Err(FreshSyncError::LockContended("held".into()))
        } else {
            Ok(1)
        }
    };
    let result = wait_for_fresh(&mut measure, Some(&mut sync), 100, 30, &|| time.get(), &mut |ms| {
        time.set(time.get() + ms)
    });
    assert_eq!(*durations.borrow(), vec![Duration::from_millis(100), Duration::from_millis(70)]);
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 30, timed_out: false, sync_error: None });
}

#[test]
fn sync_answering_at_the_deadline_ends_timed_out() {
    let time = Cell::new(5);
    let mut sync = |_: Duration| {
        time.set(105);
        Ok(1)
    };
    let result =
        wait_for_fresh(&mut || Some(2), Some(&mut sync), 100, 10, &|| time.get(), &mut |_| panic!("sleep"));
    assert!(result.timed_out);
    assert_eq!(result.sync_error, None);
    assert_eq!(result.waited_ms, 100);
}
