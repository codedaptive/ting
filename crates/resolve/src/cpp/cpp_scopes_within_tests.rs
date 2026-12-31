// codechi:test zut
//! `cpp_scopes_within`: innermost first, ending with the global scope (fork `scopesWithin`).

use super::cpp_scopes_within::cpp_scopes_within;

#[test]
fn zut_nested_scope_lists_each_enclosing_then_global() {
    assert_eq!(cpp_scopes_within("a::b::C"), ["a::b::C", "a::b", "a", ""]);
}

#[test]
fn zut_global_scope_is_only_itself() {
    assert_eq!(cpp_scopes_within(""), [""]);
}
