// codechi:test zut
//! `pattern_binders` reads the names a destructuring pattern binds.

use super::pattern_binders::pattern_binders;

fn binders(pattern: &str) -> Vec<&str> {
    pattern_binders(pattern.as_bytes()).into_iter().map(|n| std::str::from_utf8(n).unwrap()).collect()
}

// Fork dart-local-scope.ts:316-323: record, object and map patterns (a map key's text is blanked before).
#[test]
fn zit_pattern_variables_bind() {
    assert_eq!(binders("(a, b)"), ["a", "b"]);
    assert_eq!(binders("Point(:x, y: final py)"), ["x", "py"]);
    assert_eq!(binders("{'  ': v}"), ["v"]);
    assert_eq!(binders("(int a, b)"), ["a", "b"]);
}

// Fork dart-local-scope.ts:319: a rest element follows a dot, which the lookbehind refuses.
#[test]
fn zit_rest_element_does_not_bind() {
    assert_eq!(binders("[x, ...rest]"), ["x"]);
}

// Fork dart-local-scope.ts:320: `_` and reserved words never bind.
#[test]
fn zit_wildcard_and_reserved_words_do_not_bind() {
    assert_eq!(binders("(_, null, a)"), ["a"]);
}
