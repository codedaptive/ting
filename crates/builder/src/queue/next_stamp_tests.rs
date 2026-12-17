// codechi:test zut
use super::next_stamp::next_stamp;

#[test]
fn stamps_only_rise() {
    assert_eq!(next_stamp((0, 0), 1_000), (1_000, 0), "a later millisecond starts its count at 0");
    assert_eq!(next_stamp((1_000, 0), 1_000), (1_000, 1), "the same millisecond counts up");
    assert_eq!(next_stamp((1_000, 1), 900), (1_000, 2), "a clock stepping back still rises");
    assert_eq!(next_stamp((5, 0), u64::MAX), (i64::MAX, 0), "an absurd clock is capped");
}
