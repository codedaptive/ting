// codechi:test zut
use super::wall_clock_ms;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn wall_clock_is_between_surrounding_system_time_reads() {
    let now = || u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let before = now();
    let actual = wall_clock_ms();
    let after = now();
    assert!((before..=after).contains(&actual), "{before} <= {actual} <= {after}");
}
