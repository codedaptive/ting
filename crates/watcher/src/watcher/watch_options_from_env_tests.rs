// codechi:test zit
use std::time::Duration;

use super::WatchOptions;

/// The only test in the crate that touches `CCTING_WATCH_DEBOUNCE_MS`, so setting it here races nothing.
#[test]
fn applies_an_accepted_override_and_ignores_a_bad_one() {
    std::env::set_var("CCTING_WATCH_DEBOUNCE_MS", "750");
    assert_eq!(WatchOptions::from_env().debounce, Duration::from_millis(750));
    std::env::set_var("CCTING_WATCH_DEBOUNCE_MS", "5");
    assert_eq!(WatchOptions::from_env().debounce, Duration::from_millis(2000));
    std::env::remove_var("CCTING_WATCH_DEBOUNCE_MS");
    assert_eq!(WatchOptions::from_env().debounce, Duration::from_millis(2000));
}
