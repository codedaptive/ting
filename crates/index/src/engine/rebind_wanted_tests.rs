// codechi:test zit
use super::rebind_wanted::rebind_wanted;
use crate::ResolutionOutcome;
use ::resolve::store_driver::StoreResolution;

fn ran() -> ResolutionOutcome {
    ResolutionOutcome::Ran(StoreResolution::default())
}

fn delta() -> Vec<String> {
    vec!["moved".to_string()]
}

#[test]
fn a_run_resolution_with_a_delta_and_no_cancel_rebinds() {
    assert!(rebind_wanted(false, &delta(), &ran()));
}

#[test]
fn a_cancelled_sync_does_not_rebind() {
    assert!(!rebind_wanted(true, &delta(), &ran()));
}

#[test]
fn a_resolution_that_did_not_run_does_not_rebind() {
    let not_run = ResolutionOutcome::NotRun { reason: "resolution was turned off (IndexOptions::resolve)".into() };
    assert!(!rebind_wanted(false, &delta(), &not_run));
}

#[test]
fn a_failed_resolution_does_not_rebind() {
    let failed = ResolutionOutcome::Failed { error: "disk I/O error".into() };
    assert!(!rebind_wanted(false, &delta(), &failed));
}

#[test]
fn an_empty_delta_does_not_rebind() {
    assert!(!rebind_wanted(false, &[], &ran()));
}
