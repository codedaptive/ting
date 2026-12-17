// codechi:test zit
//! `can_have_hierarchy`: type-hierarchy.test.ts `canHaveHierarchy`.

use ::shared::NodeKind as K;
use crate::graph::test_support::t_node;
use crate::graph::type_hierarchy::can_have_hierarchy;

#[test]
fn is_false_for_a_function_so_the_walk_never_runs_for_one() {
    assert!(!can_have_hierarchy(&t_node("f", K::Function)));
    assert!(!can_have_hierarchy(&t_node("m", K::Method)));
    for kind in [K::Class, K::Interface, K::Struct, K::Trait] {
        assert!(can_have_hierarchy(&t_node("t", kind)));
    }
}
