use std::time::Duration;

use watcher_bursts::debounce_delay;

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn up_to_two_paths_use_the_quick_window_clamped_to_the_configured_range() {
    assert_eq!(debounce_delay(0, MS(2000)), MS(300));
    assert_eq!(debounce_delay(1, MS(2000)), MS(300));
    assert_eq!(debounce_delay(2, MS(2000)), MS(300));
    assert_eq!(debounce_delay(3, MS(2000)), MS(2000));

    assert_eq!(debounce_delay(1, MS(200)), MS(200));
    assert_eq!(debounce_delay(1, MS(50)), MS(100));
    assert_eq!(debounce_delay(5, MS(150)), MS(150));
}
