// codechi:test zut
use super::client_sweep_interval;
use std::time::Duration;

#[test]
fn every_thirty_seconds_unless_set_and_zero_turns_it_off() {
    assert_eq!(client_sweep_interval(None), Some(Duration::from_secs(30)));
    assert_eq!(
        client_sweep_interval(Some("")),
        Some(Duration::from_secs(30))
    );
    assert_eq!(
        client_sweep_interval(Some("250")),
        Some(Duration::from_millis(250))
    );
    assert_eq!(
        client_sweep_interval(Some("12.9")),
        Some(Duration::from_millis(12))
    );
    assert_eq!(client_sweep_interval(Some("0")), None);
    assert_eq!(
        client_sweep_interval(Some("-1")),
        Some(Duration::from_secs(30))
    );
    assert_eq!(
        client_sweep_interval(Some("soon")),
        Some(Duration::from_secs(30))
    );
}
