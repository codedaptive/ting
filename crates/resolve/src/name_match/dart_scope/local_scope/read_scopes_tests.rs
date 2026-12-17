// codechi:test zit
//! `read_scopes` reads every binding of a Dart file.

use super::read_scopes::read_scopes;
use super::scope::Scope;

// Fork dart-local-scope.ts:123-138: the line starts, and a parameter bound in its body.
#[test]
fn zit_parameter_scope_and_line_starts() {
    let scopes = read_scopes("void f(int a) {\n  a;\n}");
    assert_eq!(scopes.line_starts, [0, 16, 21]);
    assert_eq!(scopes.names.len(), 1);
    assert_eq!(scopes.names["a"], [Scope { start: 14, end: 21, function: false }]);
}

// Fork dart-local-scope.ts:126,130: a declaration in a string binds nothing, and neither does `_`.
#[test]
fn zit_literal_text_and_wildcards_bind_nothing() {
    assert!(read_scopes("void f() {\n  print('final value = 1;');\n}").names.is_empty());
    assert!(read_scopes("void f(_) {}").names.is_empty());
}

// Fork dart-local-scope.ts:126: a type argument's comma does not split a parameter list.
#[test]
fn zit_type_argument_commas_do_not_split_parameters() {
    let scopes = read_scopes("void f(Map<String, int> m) {}");
    assert_eq!(scopes.names.keys().collect::<Vec<_>>(), ["m"]);
}
