// codechi:test zit
use super::{parse_daemon_retry, DaemonRetry};
use std::time::Duration;

#[test]
fn five_seconds_doubling_to_five_minutes_unless_set_and_zero_turns_it_off() {
    let default = DaemonRetry {
        base: Duration::from_secs(5),
        max: Duration::from_secs(300),
    };
    assert_eq!(parse_daemon_retry(None, None), Some(default));
    assert_eq!(parse_daemon_retry(Some("x"), Some("")), Some(default));
    assert_eq!(parse_daemon_retry(Some("0"), None), None);
    assert_eq!(
        parse_daemon_retry(Some("20"), Some("100")),
        Some(DaemonRetry {
            base: Duration::from_millis(20),
            max: Duration::from_millis(100)
        })
    );
    // The cap is never below the first wait.
    assert_eq!(
        parse_daemon_retry(Some("400000"), None),
        Some(DaemonRetry {
            base: Duration::from_millis(400_000),
            max: Duration::from_millis(400_000)
        })
    );
}
