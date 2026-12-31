// codechi:test zut
//! `is_qualified_symbol`.

use crate::graph::symbol_lookup::is_qualified_symbol;

#[test]
fn classifies_bare_and_qualified_queries() {
    assert!(!is_qualified_symbol("group"));
    assert!(is_qualified_symbol("A.B.group"));
    assert!(is_qualified_symbol("A::group"));
    assert!(is_qualified_symbol("a/b"));
    assert!(!is_qualified_symbol("a:b"));
}
