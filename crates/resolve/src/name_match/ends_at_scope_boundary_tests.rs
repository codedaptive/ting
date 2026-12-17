// codechi:test zut
//! A written name must start a scope of the candidate's qualified name.

use super::ends_at_scope_boundary::ends_at_scope_boundary;

#[test]
fn equal_or_after_a_separator() {
    assert!(ends_at_scope_boundary("a::b", "a::b"));
    assert!(ends_at_scope_boundary("x::a::b", "a::b"));
    assert!(ends_at_scope_boundary("pkg.a.b", "a.b"));
}

#[test]
fn not_in_the_middle_of_a_segment() {
    assert!(!ends_at_scope_boundary("xa::b", "a::b"));
    assert!(!ends_at_scope_boundary("a::b", "x::a::b"));
    assert!(!ends_at_scope_boundary(
        "CacheShard::ComputeHash",
        "ClockCacheShard::ComputeHash"
    ));
}

#[test]
fn a_global_scope_name_is_never_a_tail() {
    assert!(!ends_at_scope_boundary("ns::Foo::bar", "::Foo::bar"));
}
