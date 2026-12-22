// codechi:test zut
use super::safe_session_key;

#[test]
fn accepts_only_nonempty_safe_keys() {
    for raw in ["", "a/b", "a\\b", "a:b", "a\0b", "a..b"] {
        assert_eq!(safe_session_key(raw), None, "{raw:?}");
    }
    assert_eq!(safe_session_key("s.2-é"), Some("s.2-é"));
}
