// codechi:test zut
use super::is_swift_type_call::is_swift_type_call;

#[test]
fn one_capitalized_receiver_then_a_lowercase_member() {
    assert!(is_swift_type_call("TestHelpers.make"));
    assert!(is_swift_type_call("Pred._x"));
    assert!(!is_swift_type_call("Self.make"));
    assert!(!is_swift_type_call("API.Tool.main"));
    assert!(!is_swift_type_call("Tool.Nested"));
    assert!(!is_swift_type_call("helpers.make"));
    assert!(!is_swift_type_call("make"));
}
