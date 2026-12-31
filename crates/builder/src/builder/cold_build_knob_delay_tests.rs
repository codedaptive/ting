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

mod integration {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::builder::builder_test_support::idle_shared;
    use crate::builder::cold_build_delay_wait::wait_cold_build_delay;

    #[test]
    fn a_set_knob_waits_its_milliseconds() {
        let (shared, _) = idle_shared("cold-build-knob-waits");
        let delay = cold_build_knob_delay(|_| Some("20".into()));
        assert_eq!(delay, Some(Duration::from_millis(20)));
        let started = Instant::now();
        let stopped = wait_cold_build_delay(&shared, "job", delay.unwrap(), || {});
        // A knob of "20" waits 20 ms and nothing stops it, so the delay runs out; a lower bound only, so load cannot
        // fail it, and a wait shorter than the knob's value does.
        assert!(!stopped, "the delay ran out, so no stop ended the wait");
        assert!(started.elapsed() >= Duration::from_millis(20), "{:?}", started.elapsed());
    }
}
