// codechi:test zut
use std::time::Duration;

use super::parse_budget;

#[test]
fn size_budget_has_fork_threshold_and_cap() {
    for (bytes, seconds) in [
        (0, 10),
        (99_999, 10),
        (100_000, 20),
        (199_999, 20),
        (691_648, 20),
        (u64::MAX, 20),
    ] {
        assert_eq!(parse_budget(bytes), Duration::from_secs(seconds), "{bytes} bytes");
    }
}
