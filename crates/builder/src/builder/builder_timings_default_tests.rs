// codechi:test zit
use std::time::Duration;

use super::BuilderTimings;

#[test]
fn the_defaults_are_the_forks() {
    let timings = BuilderTimings::default();
    assert_eq!(
        (timings.open_wait, timings.recover_wait, timings.own_retry, timings.poll),
        (Duration::from_secs(10), Duration::from_secs(10), Duration::from_secs(1), Duration::from_millis(250))
    );
    assert_eq!(timings.hold_idle_timeout, Some(Duration::from_secs(600)));
    assert_eq!(timings.store_busy_timeout, Duration::from_secs(5), "the fork's writer busy_timeout");
}
