// codechi:test zut
use super::is_swift_type_path_call::is_swift_type_path_call;

#[test]
fn two_or_more_capitalized_segments_before_the_member() {
    assert!(is_swift_type_path_call(
        "API.PackageController.GetRoute.query"
    ));
    assert!(is_swift_type_path_call("Gitlab.Error.requestFailed"));
    assert!(is_swift_type_path_call("Path.State.Detail"));
    assert!(!is_swift_type_path_call("Tool.main"));
    assert!(!is_swift_type_path_call("Self.State.make"));
    assert!(!is_swift_type_path_call("api.Tool.main"));
}
