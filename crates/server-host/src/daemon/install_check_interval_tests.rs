// codechi:test zut
use super::install_check_interval;
use std::time::Duration;

#[test]
fn install_check_interval_defaults_and_parses_milliseconds() {
    assert_eq!(install_check_interval(None), Some(Duration::from_secs(30)));
    assert_eq!(install_check_interval(Some("")), Some(Duration::from_secs(30)));
    assert_eq!(install_check_interval(Some("-1")), Some(Duration::from_secs(30)));
    assert_eq!(install_check_interval(Some("NaN")), Some(Duration::from_secs(30)));
    assert_eq!(install_check_interval(Some("garbage")), Some(Duration::from_secs(30)));
    assert_eq!(install_check_interval(Some("250")), Some(Duration::from_millis(250)));
    assert_eq!(install_check_interval(Some("250.9")), Some(Duration::from_millis(250)));
    assert_eq!(install_check_interval(Some("0")), None);
}
