// codechi:test zut
use std::time::{Duration, Instant};

use super::idle_remaining::idle_remaining;

#[test]
fn only_continuous_idle_time_counts() {
    let start = Instant::now();
    let mut since = None;
    for (second, idle, remaining) in [
        (0, true, Some(60)), (59, true, Some(1)), (60, false, None),
        (72, true, Some(60)), (132, true, Some(0)), (133, true, Some(0)),
    ] {
        let now = start + Duration::from_secs(second);
        assert_eq!(idle_remaining(&mut since, idle, now, Duration::from_secs(60)), remaining.map(Duration::from_secs));
    }
}
