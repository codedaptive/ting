// codechi:test zit
use std::collections::{HashMap, HashSet};

use super::CppBraceScopes;

#[test]
fn names_the_namespaces_around_an_offset() {
    // `a { b { } }`, `b` a named namespace inside the unnamed `a`.
    let closes = HashMap::from([(0, 10), (4, 8)]);
    let scopes = CppBraceScopes::new(b"{ b { } } ", closes, vec![(4, "a::b".into())], &HashSet::from([0, 4]));
    assert_eq!(scopes.namespaces_at(6), vec!["a::b"]);
    assert!(scopes.namespaces_at(2).is_empty());
    assert!(scopes.namespaces_at(9).is_empty());
}
