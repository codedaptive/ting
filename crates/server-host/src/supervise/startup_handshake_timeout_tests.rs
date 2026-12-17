// codechi:test zut
use super::startup_handshake_timeout;
use std::time::Duration;

#[test]
fn fifteen_minutes_unless_set_and_zero_or_less_turns_it_off() {
    let default = Some(Duration::from_secs(900));
    assert_eq!(startup_handshake_timeout(None), default);
    assert_eq!(startup_handshake_timeout(Some("")), default);
    assert_eq!(startup_handshake_timeout(Some("later")), default);
    assert_eq!(
        startup_handshake_timeout(Some("1500.7")),
        Some(Duration::from_millis(1500))
    );
    assert_eq!(startup_handshake_timeout(Some("0")), None);
    assert_eq!(startup_handshake_timeout(Some("-5")), None);
}
