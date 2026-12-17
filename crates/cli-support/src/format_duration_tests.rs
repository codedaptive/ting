// codechi:test zut
use super::format_duration;

#[test]
fn milliseconds_seconds_then_minutes_as_the_fork() {
    assert_eq!(format_duration(999), "999ms");
    assert_eq!(format_duration(1_000), "1.0s");
    assert_eq!(format_duration(59_940), "59.9s");
    assert_eq!(format_duration(61_000), "1m 1s");
    assert_eq!(format_duration(3_725_600), "62m 6s");
}
