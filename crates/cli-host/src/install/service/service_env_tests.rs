// codechi:test zut
use super::service_env::service_env;
use std::path::Path;

#[test]
fn zut_service_env_pins_the_state_dir() {
    let expected = [
        ("CCTING_DAEMON_INTERNAL", "1"),
        ("CCTING_LOGIN_SERVICE", "1"),
        ("CCTING_STATE_DIR", "/home/u/.local/state/ccting"),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()));
    assert_eq!(service_env(Path::new("/home/u/.local/state/ccting")), expected);
}
