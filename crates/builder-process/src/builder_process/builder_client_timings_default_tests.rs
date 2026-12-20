// codechi:test rit
use std::time::Duration;

use super::BuilderClientTimings;

#[test]
fn the_forks_values() {
    let timings = BuilderClientTimings::default();
    assert_eq!(timings.restart_min, Duration::from_millis(200));
    assert_eq!(timings.restart_max, Duration::from_secs(5));
    assert_eq!(timings.stable_run, Duration::from_secs(10));
    assert_eq!(timings.up_wait, Duration::from_secs(8), "the fork's restart_max + START_UP (5 s + 3 s)");
    assert_eq!(timings.ensure_timeout, Duration::from_secs(120));
    assert_eq!(timings.stop_wait, Duration::from_secs(5));
}
