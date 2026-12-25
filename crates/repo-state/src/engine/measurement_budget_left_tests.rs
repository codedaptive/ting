// codechi:test zut
use super::measurement_budget_left::measurement_budget_left;
use std::time::{Duration, Instant};

#[test]
fn budget_left_is_the_remaining_time_or_none_once_the_clock_reaches_the_timeout() {
    let rows = [
        (
            "clock before the deadline",
            Duration::from_secs(3600),
            Duration::from_secs(1000),
            Some(Duration::from_secs(2600)),
        ),
        (
            "clock exactly at the timeout",
            Duration::from_secs(3600),
            Duration::from_secs(3600),
            None,
        ),
        (
            "clock past the timeout",
            Duration::from_secs(3600),
            Duration::from_secs(4000),
            None,
        ),
        ("zero timeout", Duration::ZERO, Duration::ZERO, None),
    ];
    for (name, timeout, clock_elapsed, expected) in rows {
        let start = Instant::now();
        let clock = move || start + clock_elapsed;
        assert_eq!(
            measurement_budget_left(timeout, start, Instant::now(), &clock),
            expected,
            "{name}"
        );
    }
}
