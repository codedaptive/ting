// codechi:test zit
// No test here stores into DEFAULT_MEASUREMENT_TIMEOUT: every src unit test shares one binary, and others read the
// 8 s default through `ChangesSinceIndexOptions::default()`.

use std::time::Duration;

use super::default_measurement_timeout::DEFAULT_MEASUREMENT_TIMEOUT;
use super::load_timeout::load_timeout;

#[test]
fn the_process_default_starts_at_the_forks_eight_second_bound() {
    assert_eq!(load_timeout(&DEFAULT_MEASUREMENT_TIMEOUT), Duration::from_millis(8_000));
}
