// codechi:test rit
use super::open_synthesis::open_synthesis;
use ::store::StoreError;
use std::cell::Cell;

#[test]
fn already_pending_skips_both_closures() {
    let mut pending = true;
    let opens_calls = Cell::new(0);
    let mark_calls = Cell::new(0);
    let result = open_synthesis(
        &mut pending,
        || { opens_calls.set(opens_calls.get() + 1); Ok(true) },
        || { mark_calls.set(mark_calls.get() + 1); Ok(()) },
    );
    assert!(result.is_ok());
    assert!(pending);
    assert_eq!(opens_calls.get(), 0);
    assert_eq!(mark_calls.get(), 0);
}

#[test]
fn file_that_does_not_open_synthesis_is_not_marked() {
    let mut pending = false;
    let opens_calls = Cell::new(0);
    let mark_calls = Cell::new(0);
    let result = open_synthesis(
        &mut pending,
        || { opens_calls.set(opens_calls.get() + 1); Ok(false) },
        || { mark_calls.set(mark_calls.get() + 1); Ok(()) },
    );
    assert!(result.is_ok());
    assert!(!pending);
    assert_eq!(opens_calls.get(), 1);
    assert_eq!(mark_calls.get(), 0);
}

#[test]
fn file_that_opens_synthesis_marks_pending_once() {
    let mut pending = false;
    let opens_calls = Cell::new(0);
    let mark_calls = Cell::new(0);
    let result = open_synthesis(
        &mut pending,
        || { opens_calls.set(opens_calls.get() + 1); Ok(true) },
        || { mark_calls.set(mark_calls.get() + 1); Ok(()) },
    );
    assert!(result.is_ok());
    assert!(pending);
    assert_eq!(opens_calls.get(), 1);
    assert_eq!(mark_calls.get(), 1);
}

#[test]
fn opens_error_is_returned_without_marking_pending() {
    let mut pending = false;
    let opens_calls = Cell::new(0);
    let mark_calls = Cell::new(0);
    let result = open_synthesis(
        &mut pending,
        || { opens_calls.set(opens_calls.get() + 1); Err(StoreError::NoIndex { path: "opens-failure".into() }) },
        || { mark_calls.set(mark_calls.get() + 1); Ok(()) },
    );
    assert_eq!(result.unwrap_err().to_string(), "no index at opens-failure");
    assert!(!pending);
    assert_eq!(opens_calls.get(), 1);
    assert_eq!(mark_calls.get(), 0);
}

#[test]
fn mark_error_is_returned_and_pending_stays_false() {
    let mut pending = false;
    let opens_calls = Cell::new(0);
    let mark_calls = Cell::new(0);
    let result = open_synthesis(
        &mut pending,
        || { opens_calls.set(opens_calls.get() + 1); Ok(true) },
        || { mark_calls.set(mark_calls.get() + 1); Err(StoreError::NoIndex { path: "mark-failure".into() }) },
    );
    assert_eq!(result.unwrap_err().to_string(), "no index at mark-failure");
    assert!(!pending);
    assert_eq!(opens_calls.get(), 1);
    assert_eq!(mark_calls.get(), 1);
}
