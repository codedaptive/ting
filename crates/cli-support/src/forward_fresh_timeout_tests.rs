// codechi:test zut

use super::forward_fresh_timeout::forward_fresh_timeout;
use std::collections::BTreeMap;

#[test]
fn zut_forward_fresh_timeout() {
    for timeout in [None, Some("0"), Some("1250")] {
        let mut settings = BTreeMap::from([("HOME".to_owned(), "/home".to_owned())]);
        let env = |name: &str| match name {
            "CCTING_FRESH_TIMEOUT_MS" => timeout.map(str::to_owned),
            _ => None,
        };
        forward_fresh_timeout(&env, &mut settings);
        assert_eq!(settings.get("CCTING_FRESH_TIMEOUT_MS").map(String::as_str), timeout, "{timeout:?}");
        assert_eq!(settings["HOME"], "/home", "{timeout:?}");
    }
}
