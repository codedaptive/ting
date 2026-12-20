// codechi:test rit
use std::time::Duration;

#[test]
fn hold_teardown_bound_is_two_seconds() {
    assert_eq!(super::builder_service_stop::HOLD_TEARDOWN, Duration::from_secs(2));
}
