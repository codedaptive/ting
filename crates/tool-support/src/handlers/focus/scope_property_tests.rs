// codechi:test rit
use super::*;
#[test]
fn scope_is_only_a_public_override_not_a_session_identity() {
    let p = scope_property();
    assert_eq!(p["type"], "string");
    assert_eq!(p["enum"], serde_json::json!(["focus", "repo"]));
    assert!(p["description"]
        .as_str()
        .unwrap()
        .contains("Has no effect when the session has no focus."));
}
