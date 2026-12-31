// codechi:test zut
//! Tests of `removal_outcome`: what a removal's result reports, without the disk.

use super::removal_outcome::removal_outcome;
use std::io;

#[test]
fn zut_removed_record_reports_true() {
    assert!(removal_outcome(Ok(())).unwrap());
}

#[test]
fn zut_missing_record_reports_false() {
    assert!(!removal_outcome(Err(io::ErrorKind::NotFound.into())).unwrap());
}

#[test]
fn zut_other_failure_is_returned() {
    let err = removal_outcome(Err(io::ErrorKind::PermissionDenied.into())).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
}
