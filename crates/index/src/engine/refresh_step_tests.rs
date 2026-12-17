// codechi:test rit
use super::refresh_step::refresh_step;
use crate::ResolutionOutcome;
use ::resolve::store_driver::StoreResolution;
use ::store::StoreError;
use std::cell::Cell;

fn ran() -> ResolutionOutcome {
    ResolutionOutcome::Ran(StoreResolution::default())
}

#[test]
fn successful_resolution_refreshes_once_with_a_count() {
    let calls = Cell::new(0);
    let result = refresh_step(false, &ran(), || {
        calls.set(calls.get() + 1);
        Ok(Some(7))
    });
    assert!(result.is_ok());
    assert_eq!(calls.get(), 1);
}

#[test]
fn successful_resolution_refreshes_once_without_a_count() {
    let calls = Cell::new(0);
    let result = refresh_step(false, &ran(), || {
        calls.set(calls.get() + 1);
        Ok(None)
    });
    assert!(result.is_ok());
    assert_eq!(calls.get(), 1);
}

#[test]
fn refresh_error_is_returned_after_successful_resolution() {
    let calls = Cell::new(0);
    let result = refresh_step(false, &ran(), || {
        calls.set(calls.get() + 1);
        Err(StoreError::NoIndex { path: "refresh-failure".into() })
    });
    assert_eq!(result.unwrap_err().to_string(), "no index at refresh-failure");
    assert_eq!(calls.get(), 1);
}

#[test]
fn cancelled_sync_does_not_refresh_after_resolution() {
    let calls = Cell::new(0);
    let result = refresh_step(true, &ran(), || {
        calls.set(calls.get() + 1);
        Ok(None)
    });
    assert!(result.is_ok());
    assert_eq!(calls.get(), 0);
}

#[test]
fn resolution_not_run_does_not_refresh() {
    let calls = Cell::new(0);
    let outcome = ResolutionOutcome::NotRun { reason: "disabled".into() };
    let result = refresh_step(false, &outcome, || {
        calls.set(calls.get() + 1);
        Ok(None)
    });
    assert!(result.is_ok());
    assert_eq!(calls.get(), 0);
}

#[test]
fn failed_resolution_does_not_refresh() {
    let calls = Cell::new(0);
    let outcome = ResolutionOutcome::Failed { error: "resolution failed".into() };
    let result = refresh_step(false, &outcome, || {
        calls.set(calls.get() + 1);
        Ok(None)
    });
    assert!(result.is_ok());
    assert_eq!(calls.get(), 0);
}
