// codechi:test zit
use std::collections::{HashMap, HashSet};

use super::CppBraceScopes;

#[test]
fn places_an_offset_on_its_line() {
    let scopes = CppBraceScopes::new(b"ab\ncd\n", HashMap::new(), Vec::new(), &HashSet::new());
    assert_eq!(scopes.position_of(0), (1, 0));
    assert_eq!(scopes.position_of(2), (1, 2));
    assert_eq!(scopes.position_of(3), (2, 0));
    assert_eq!(scopes.position_of(6), (3, 0));
}
