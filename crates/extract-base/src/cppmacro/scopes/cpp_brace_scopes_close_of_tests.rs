// codechi:test zit
use std::collections::{HashMap, HashSet};

use super::CppBraceScopes;

#[test]
fn gives_the_close_of_an_open_brace_only() {
    let scopes = CppBraceScopes::new(b"{ { } }", HashMap::from([(0, 6), (2, 4)]), Vec::new(), &HashSet::new());
    assert_eq!(scopes.close_of(2), Some(4));
    assert_eq!(scopes.close_of(3), None);
}
