// codechi:test zut
use crate::database::STATUS_BUSY_TIMEOUT_SECS;

#[test]
fn status_busy_timeout_constant_is_zero() {
    assert_eq!(STATUS_BUSY_TIMEOUT_SECS, 0.0);
}
