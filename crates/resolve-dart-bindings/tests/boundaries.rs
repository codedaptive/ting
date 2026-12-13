use resolve_dart_bindings::read_scopes;

#[test]
fn source_bindings() {
    let empty = read_scopes("");
    assert_eq!(empty.line_starts, [0]);
    assert!(empty.names.is_empty());
    let code = "void f(int arg, int _) {\n var name = 'var other = 1;'; /* var lost = 2; */ }";
    let scopes = read_scopes(code);
    assert_eq!(scopes.line_starts, [0, code.find('\n').unwrap() + 1]);
    assert!(scopes.names.contains_key("arg"));
    assert!(scopes.names.contains_key("name"));
    for name in ["_", "other", "lost"] {
        assert!(!scopes.names.contains_key(name));
    }
}
