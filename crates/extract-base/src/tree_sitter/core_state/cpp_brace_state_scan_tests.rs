// codechi:test zit
use super::CppBraceState;

#[test]
fn balanced_braces_scan_and_byte_offsets_map_to_utf16() {
    let source = "// é\nnamespace n { class A {}; }";
    let state = CppBraceState::scan(source).unwrap();
    // `é` is two bytes and one UTF-16 unit, so every byte after it sits one unit earlier.
    assert_eq!(state.utf16_at.len(), source.len() + 1);
    let brace = source.find('{').unwrap();
    assert_eq!(state.utf16_at[brace], brace - 1);
    assert_eq!(state.scopes.namespaces_at(brace), vec!["n".to_string()]);
    assert!(state.class_scope_ids.is_empty());
}

#[test]
fn unbalanced_braces_give_no_state() {
    assert!(CppBraceState::scan("class A { void f() {").is_none());
}
