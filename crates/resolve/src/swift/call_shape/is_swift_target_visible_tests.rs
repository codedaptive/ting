// codechi:test zut
use super::is_swift_target_visible::is_swift_target_visible;

#[test]
fn a_test_target_or_playground_is_seen_only_from_inside() {
    assert!(is_swift_target_visible(
        "Sources/App/A.swift",
        "Tests/AppTests/T.swift"
    ));
    assert!(!is_swift_target_visible(
        "Tests/AppTests/H.swift",
        "Sources/App/A.swift"
    ));
    assert!(is_swift_target_visible(
        "Tests/AppTests/H.swift",
        "Tests/AppTests/Sub/T.swift"
    ));
    assert!(!is_swift_target_visible(
        "Demo/Chart.playground/Contents.swift",
        "Sources/A.swift"
    ));
}
