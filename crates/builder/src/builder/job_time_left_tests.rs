// codechi:test zut
use std::time::Duration;

use super::job_time_left::job_time_left;

#[test]
fn job_time_left_is_zero_at_and_after_the_deadline() {
    for (now_ms, expected) in [(975, Duration::from_millis(25)), (1_000, Duration::ZERO), (1_001, Duration::ZERO)] {
        assert_eq!(job_time_left(1_000, now_ms), expected, "now_ms={now_ms}");
    }
}
