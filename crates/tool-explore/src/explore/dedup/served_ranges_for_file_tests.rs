// codechi:test zut
use super::*;
#[test]
fn no_history_is_never_held() {
    assert!(served_ranges_for_file(None, "a", "fingerprint").is_empty());
}
