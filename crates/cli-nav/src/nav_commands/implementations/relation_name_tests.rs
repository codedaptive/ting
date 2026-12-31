// codechi:test rit
//! Relation names (fork 4fdda779 src/bin/codegraph.ts:2959, `relation: e.relation`: the edge kind's name).

use super::relation_name;
use ::graph::graph::type_hierarchy::HierarchyRelation;

#[test]
fn zut_relations_are_named_as_their_edge_kinds() {
    assert_eq!(relation_name(HierarchyRelation::Implements), "implements");
    assert_eq!(relation_name(HierarchyRelation::Extends), "extends");
}
