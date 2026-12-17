// codechi:test zit
use std::collections::HashMap;

use super::{CppBraceScopes, NestedIntervals};

#[test]
fn compares_by_its_parts() {
    let a = CppBraceScopes {
        closes: HashMap::from([(0, 1)]),
        namespaces: NestedIntervals::new(),
        scopes: NestedIntervals::new(),
        line_starts: vec![0],
    };
    assert_eq!(a.clone(), a);
    assert_ne!(a, CppBraceScopes { line_starts: vec![0, 3], ..a.clone() });
}
