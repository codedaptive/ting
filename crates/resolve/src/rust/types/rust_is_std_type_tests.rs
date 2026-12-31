// codechi:test zut
//! Sibling unit tests of `rust_is_std_type`: a name in the std whitelist, matched exactly and case-sensitively. A project type
//! or a lowercase spelling of a std type is not one.

use super::rust_is_std_type::rust_is_std_type;

#[test]
fn std_types_on_the_whitelist_are_std() {
    for name in ["String", "NonNull", "Option", "Vec", "Pin", "u8"] {
        assert!(rust_is_std_type(name), "{name}");
    }
}

#[test]
fn a_project_type_is_not_std() {
    assert!(!rust_is_std_type("Thing"));
}

/// Enhanced control (case): the whitelist is exact, so a lowercase `string` is not `String`.
#[test]
fn the_whitelist_is_case_sensitive() {
    assert!(!rust_is_std_type("string"));
}
