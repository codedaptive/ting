// codechi:test zut
//! Tests for `is_fn_trait_name`.

use super::is_fn_trait_name;

#[test]
fn recognizes_fn_trait_names() {
    for (name, expected) in [
        ("Fn", true),
        ("FnMut", true),
        ("FnOnce", true),
        ("std::ops::Fn", true),
        ("core::ops::FnMut", true),
        ("::std::ops::FnOnce", true),
        ("::core::ops::Fn", true),
        ("custom::Fn", false),
        ("ops::Fn", false),
        ("crate::Fn", false),
        ("std::Fn", false),
        ("std::ops::Other", false),
        ("Fnx", false),
        ("f", false),
    ] {
        assert_eq!(is_fn_trait_name(name), expected, "name: {name}");
    }
}
