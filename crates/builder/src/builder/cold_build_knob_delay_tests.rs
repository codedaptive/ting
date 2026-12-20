// codechi:test zit
use std::cell::Cell;

use super::cold_build_knob_delay::cold_build_knob_delay;

#[test]
fn the_knobs_name_with_a_small_value_gives_that_delay() {
    let calls = Cell::new(0);
    let delay = cold_build_knob_delay(|name| {
        calls.set(calls.get() + 1);
        (name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string())
    });
    assert_eq!(delay, Some(std::time::Duration::from_millis(25)));
    assert_eq!(calls.get(), 1);
}

#[test]
fn an_unset_knob_gives_no_delay() {
    assert_eq!(cold_build_knob_delay(|_| None), None);
}

#[test]
fn a_misspelt_name_is_not_read() {
    let delay = cold_build_knob_delay(|name| {
        (name != "CCTING_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string())
    });
    assert_eq!(delay, None);
}
