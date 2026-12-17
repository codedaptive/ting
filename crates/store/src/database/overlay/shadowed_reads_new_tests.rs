// codechi:test zit
use std::collections::{BTreeSet, HashSet};

use super::shadowed_reads::ShadowedReads;
use crate::database::test_store::node;

#[test]
fn hides_the_given_nodes_and_replaces_nothing() {
    let shadow = ShadowedReads::new(
        BTreeSet::from(["a.ts".to_string()]),
        vec![node("a1", "a", "a.ts", 1), node("a2", "b", "a.ts", 2)],
        HashSet::new(),
        HashSet::new(),
    );
    assert!(shadow.hides_node("a1") && shadow.hides_node("a2"));
    assert!(!shadow.hides_node("b1"));
    assert!(shadow.replaced.is_empty());
    assert!(shadow.in_place.is_empty());
}
