// codechi:test zit
//! `count_implementers`: type-hierarchy.test.ts `countImplementers`.

use ::shared::EdgeKind;
use crate::graph::reader::GraphReader;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::hierarchy_fixture;
use crate::graph::test_support::t_node;
use crate::graph::type_hierarchy::build_type_hierarchy;
use crate::graph::type_hierarchy::count_implementers;

#[test]
fn counts_distinct_types_and_agrees_with_the_fan() {
    let g = hierarchy_fixture();
    let plugin = g.node_by_id("Plugin").unwrap();
    let h = build_type_hierarchy(&g, &plugin, true).unwrap();
    assert_eq!(count_implementers(&g, "Plugin"), h.direct_subtypes);
}

#[test]
fn is_zero_for_a_type_nothing_extends() {
    assert_eq!(count_implementers(&hierarchy_fixture(), "Tile"), 0);
}

#[test]
fn a_type_tied_by_two_edges_is_one_implementation() {
    use ::shared::NodeKind::Class;
    use ::shared::NodeKind::Interface;
    let g = InMemoryGraph::new(
        vec![t_node("I", Interface), t_node("C", Class)],
        vec![
            edge("C", "I", EdgeKind::Extends, Some(1)),
            edge("C", "I", EdgeKind::Implements, Some(1)),
        ],
        vec![],
    );
    assert_eq!(count_implementers(&g, "I"), 1);
    let h = build_type_hierarchy(&g, &g.node_by_id("I").unwrap(), true).unwrap();
    assert_eq!(h.descendants.len(), 1);
    assert_eq!(h.direct_subtypes, 1);
}
