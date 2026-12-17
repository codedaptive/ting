// codechi:test zut
use std::time::Duration;

use super::debounce_delay::debounce_delay;

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn a_lone_save_or_a_pair_uses_the_quick_window() {
    assert_eq!(debounce_delay(0, MS(2000)), MS(300));
    assert_eq!(debounce_delay(1, MS(2000)), MS(300));
    assert_eq!(debounce_delay(2, MS(2000)), MS(300));
    assert_eq!(debounce_delay(3, MS(2000)), MS(2000));
}

#[test]
fn the_quick_window_never_exceeds_the_debounce_and_never_drops_below_100ms() {
    assert_eq!(debounce_delay(1, MS(200)), MS(200));
    assert_eq!(debounce_delay(1, MS(50)), MS(100));
    assert_eq!(debounce_delay(5, MS(150)), MS(150));
}
