// codechi:test zit
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use super::await_condition::await_condition;

#[test]
fn returns_true_for_an_already_satisfied_condition_with_zero_limit() {
    let state = Mutex::new(true);
    let changed = Condvar::new();
    assert!(await_condition(&changed, state.lock().unwrap(), |value| *value, Duration::ZERO));
}

#[test]
fn returns_false_for_an_unsatisfied_condition_with_zero_limit() {
    let state = Mutex::new(false);
    let changed = Condvar::new();
    assert!(!await_condition(&changed, state.lock().unwrap(), |value| *value, Duration::ZERO));
}
