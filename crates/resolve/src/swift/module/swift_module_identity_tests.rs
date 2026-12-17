// codechi:test zut
//! A SwiftPM module's identity.

use super::swift_module_identity;

#[test]
fn the_path_up_to_the_module_directory() {
    assert_eq!(
        swift_module_identity("Packages/P/Sources/Core/A.swift").as_deref(),
        Some("Packages/P/Sources/Core")
    );
    assert_eq!(
        swift_module_identity("Sources/Core/Deep/A.swift").as_deref(),
        Some("Sources/Core")
    );
}

#[test]
fn two_packages_core_targets_differ() {
    assert_ne!(
        swift_module_identity("Packages/P/Sources/Core/A.swift"),
        swift_module_identity("Packages/Q/Sources/Core/A.swift")
    );
}

#[test]
fn no_module_no_identity() {
    assert_eq!(swift_module_identity("Sources/A.swift"), None);
    assert_eq!(swift_module_identity("App/A.swift"), None);
}
