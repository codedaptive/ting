// codechi:test zut
//! The stdlib method names a call needs receiver evidence for.

use super::is_swift_std_method_name;

#[test]
fn collection_foundation_uikit_and_combine_names_are_listed() {
    for name in [
        "append",
        "map",
        "compactMap",
        "hasPrefix",
        "addSubview",
        "addObserver",
        "eraseToAnyPublisher",
        "union",
    ] {
        assert!(is_swift_std_method_name(name), "{name}");
    }
}

#[test]
fn names_project_types_often_carry_are_left_out() {
    for name in ["cancel", "resume", "store", "validate", "load", "Append"] {
        assert!(!is_swift_std_method_name(name), "{name}");
    }
}
