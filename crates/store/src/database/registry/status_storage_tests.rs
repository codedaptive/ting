use crate::database::registry::status_storage::STATUS_BUSY_TIMEOUT_SECS;

#[test]
fn status_storage_busy_timeout_is_zero() {
    assert_eq!(STATUS_BUSY_TIMEOUT_SECS, 0.0);
}
