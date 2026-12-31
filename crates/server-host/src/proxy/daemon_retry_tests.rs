// codechi:test zut
use super::DaemonRetry;
use std::time::Duration;

#[test]
fn the_first_wait_and_the_longest() {
    let retry = DaemonRetry {
        base: Duration::from_millis(1),
        max: Duration::from_millis(2),
    };
    assert!(retry.base < retry.max);
    assert_eq!(retry, retry.clone());
}
