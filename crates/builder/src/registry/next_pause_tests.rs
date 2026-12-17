// codechi:test zut
use super::next_pause;
use std::time::Duration;

#[test]
fn pause_doubles_until_capped_at_one_hundred_milliseconds() {
    for (input, expected) in [
        (1, 2),
        (2, 4),
        (4, 8),
        (8, 16),
        (16, 32),
        (32, 64),
        (64, 100),
        (100, 100),
        (150, 100),
    ] {
        assert_eq!(next_pause(Duration::from_millis(input)), Duration::from_millis(expected));
    }
}
