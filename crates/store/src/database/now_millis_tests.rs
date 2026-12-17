// codechi:test zut
//! `now_millis`: milliseconds, not seconds or microseconds.

use super::now_millis::now_millis;

#[test]
fn is_milliseconds_since_the_epoch() {
    // 2023-11-14T22:13:20Z is 1_700_000_000_000 ms; 1e14 ms is the year 5138, which a microsecond clock passes.
    let now = now_millis();
    assert!(now > 1_700_000_000_000, "{now}");
    assert!(now < 100_000_000_000_000, "{now}");
}
