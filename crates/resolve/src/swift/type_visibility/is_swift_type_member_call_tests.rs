// codechi:test zut
use super::is_swift_type_member_call::is_swift_type_member_call;

#[test]
fn capitalized_receivers_then_any_member() {
    assert!(is_swift_type_member_call("MyTool.main"));
    assert!(is_swift_type_member_call("API.Tool.main"));
    assert!(is_swift_type_member_call("Tool.Nested"));
    assert!(!is_swift_type_member_call("Self.main"));
    assert!(!is_swift_type_member_call("tool.main"));
    assert!(!is_swift_type_member_call("main"));
}
