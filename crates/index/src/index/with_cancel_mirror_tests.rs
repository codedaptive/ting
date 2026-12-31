// codechi:test rit
use std::sync::atomic::{AtomicBool, Ordering};

use ::extract_base::ExtractCancel;

use super::with_cancel_mirror;

#[test]
fn no_flag_leaves_token_unset() {
    let token = ExtractCancel::new();
    with_cancel_mirror(None, &token, || ());
    assert!(!token.is_set());
}

#[test]
fn preset_flag_sets_token_before_run_starts() {
    let token = ExtractCancel::new();
    let flag = AtomicBool::new(true);
    with_cancel_mirror(Some(&flag), &token, || assert!(token.is_set()));
}

#[test]
fn flag_set_by_run_sets_token_before_return() {
    let token = ExtractCancel::new();
    let flag = AtomicBool::new(false);
    with_cancel_mirror(Some(&flag), &token, || flag.store(true, Ordering::Relaxed));
    assert!(token.is_set());
}

#[test]
fn unset_flag_leaves_token_unset() {
    let token = ExtractCancel::new();
    let flag = AtomicBool::new(false);
    with_cancel_mirror(Some(&flag), &token, || ());
    assert!(!token.is_set());
}

#[test]
fn mirror_returns_the_run_value() {
    let token = ExtractCancel::new();
    assert_eq!(with_cancel_mirror(None, &token, || 42), 42);
}
