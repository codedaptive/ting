// codechi:test zit
use std::collections::{HashMap, HashSet};

use super::CppBraceScopes;

#[test]
fn holds_only_inside_namespace_braces() {
    // A namespace at 0..10 holding a class body at 4..8.
    let closes = HashMap::from([(0, 10), (4, 8)]);
    let scopes = CppBraceScopes::new(b"{ c { } } ", closes, Vec::new(), &HashSet::from([0]));
    assert!(scopes.at_namespace_scope(2));
    assert!(!scopes.at_namespace_scope(6));
    assert!(scopes.at_namespace_scope(10));
}
