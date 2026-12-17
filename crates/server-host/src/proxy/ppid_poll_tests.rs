// codechi:test zut
use super::ppid_poll;
use std::time::Duration;

#[test]
fn five_seconds_unless_set_and_zero_is_off() {
    let five = Some(Duration::from_secs(5));
    assert_eq!(ppid_poll(None), five);
    assert_eq!(ppid_poll(Some("x")), five);
    assert_eq!(ppid_poll(Some("-1")), five);
    assert_eq!(ppid_poll(Some("250")), Some(Duration::from_millis(250)));
    assert_eq!(ppid_poll(Some("0")), None);
}
