// codechi:test zit
use std::collections::{HashMap, HashSet};

use super::CppBraceScopes;

#[test]
fn builds_the_intervals_and_line_starts() {
    // Braces at 2..19 (a namespace), 7..9 and 14..16.
    let view = b"n {\n a { }\n b { }\n }";
    let closes = HashMap::from([(2, 19), (7, 9), (14, 16)]);
    let scopes = CppBraceScopes::new(view, closes.clone(), vec![(2, "n".into())], &HashSet::from([2]));
    assert_eq!(scopes.closes, closes);
    assert_eq!(scopes.namespaces.values, vec!["n"]);
    assert_eq!(scopes.scopes.opens, vec![2, 7, 14]);
    assert_eq!(scopes.scopes.values, vec![true, false, false]);
    assert_eq!(scopes.line_starts, vec![0, 4, 11, 18]);
}

#[test]
fn leaves_out_an_interval_that_crosses_another() {
    let closes = HashMap::from([(0, 5), (3, 8)]);
    let scopes = CppBraceScopes::new(b"         ", closes, Vec::new(), &HashSet::new());
    assert_eq!(scopes.scopes.opens, vec![0]);
}
