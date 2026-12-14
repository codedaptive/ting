use index_time::{elapsed_ms, epoch_ms};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn epoch_boundaries() {
    assert_eq!(epoch_ms(UNIX_EPOCH - Duration::from_secs(1)), 0);
    assert_eq!(epoch_ms(UNIX_EPOCH), 0);
    assert_eq!(epoch_ms(UNIX_EPOCH + Duration::from_micros(1250)), 1);
}

#[test]
fn durations() {
    assert_eq!(elapsed_ms(Duration::ZERO), 0.0);
    assert_eq!(elapsed_ms(Duration::from_micros(1250)), 1.25);
}
