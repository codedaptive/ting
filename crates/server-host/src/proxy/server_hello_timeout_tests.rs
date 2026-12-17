// codechi:test zut
use super::SERVER_HELLO_TIMEOUT;
use std::time::Duration;

#[test]
fn is_three_seconds() {
    assert_eq!(SERVER_HELLO_TIMEOUT, Duration::from_secs(3));
}
