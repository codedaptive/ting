// codechi:test zut
use std::cell::RefCell;
use std::time::Duration;

use super::cold_build_knob_wait::cold_build_knob_wait;

#[test]
fn the_knobs_name_with_a_small_value_waits_once_for_that_delay() {
    let waits = RefCell::new(Vec::new());
    cold_build_knob_wait(
        |name| (name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string()),
        |delay| waits.borrow_mut().push(delay),
    );
    assert_eq!(*waits.borrow(), vec![Duration::from_millis(25)]);
}

#[test]
fn an_unset_knob_does_not_wait() {
    let waits = RefCell::new(Vec::new());
    cold_build_knob_wait(|_| None, |delay| waits.borrow_mut().push(delay));
    assert!(waits.borrow().is_empty());
}
