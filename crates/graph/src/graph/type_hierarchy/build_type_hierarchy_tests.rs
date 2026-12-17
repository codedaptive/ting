// codechi:test zit
//! `build_type_hierarchy`: type-hierarchy.test.ts "upward", "the fan", "Go implicit satisfaction",
//! "overrides" and "the descendant bound".

use crate::graph::reader::GraphReader;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::hierarchy_fixture;
use crate::graph::test_support::stub_fan;
use crate::graph::type_hierarchy::build_type_hierarchy;
use crate::graph::type_hierarchy::HierarchyRelation;
use crate::graph::type_hierarchy::TypeHierarchy;
use crate::graph::type_hierarchy::DISPATCH_MIN_IMPLEMENTERS;
use crate::graph::type_hierarchy::MAX_DESCENDANTS;

fn build(g: &InMemoryGraph, id: &str) -> TypeHierarchy {
    build_type_hierarchy(g, &g.node_by_id(id).unwrap(), true).unwrap()
}

#[test]
fn walks_past_the_direct_parent_to_the_whole_chain() {
    let g = hierarchy_fixture();
    let h = build(&g, "Tile");
    let got: Vec<(String, u32, HierarchyRelation)> = h
        .ancestors
        .iter()
        .map(|a| (a.node.name.clone(), a.depth, a.relation))
        .collect();
    assert_eq!(
        got,
        [
            ("Square".to_string(), 1, HierarchyRelation::Extends),
            ("Shape".to_string(), 2, HierarchyRelation::Extends),
            ("Drawable".to_string(), 3, HierarchyRelation::Implements),
        ]
    );
}

#[test]
fn returns_every_direct_subtype_before_any_indirect_one() {
    let g = hierarchy_fixture();
    let h = build(&g, "Shape");
    let got: Vec<(&str, u32, &str)> = h
        .descendants
        .iter()
        .map(|d| (d.node.name.as_str(), d.depth, d.parent_id.as_str()))
        .collect();
    // An indirect subtype hangs off its own parent, not off the focus.
    assert_eq!(got, [("Square", 1, "Shape"), ("Tile", 2, "Square")]);
    assert_eq!(h.direct_subtypes, 1);
}

#[test]
fn calls_a_nine_implementation_interface_polymorphic() {
    let g = hierarchy_fixture();
    let h = build(&g, "Plugin");
    assert!(h.direct_implementers >= DISPATCH_MIN_IMPLEMENTERS);
    assert!(h.polymorphic);
    assert_eq!(
        h.direct_subtypes,
        h.descendants.iter().filter(|d| d.depth == 1).count()
    );
    // A level is sorted by name.
    assert_eq!(h.descendants[0].node.name, "AlphaPlugin");
    assert_eq!(h.descendants[8].node.name, "IndiaPlugin");
}

#[test]
fn does_not_call_a_two_implementation_interface_polymorphic_and_marks_go_synthesis() {
    let g = hierarchy_fixture();
    let h = build(&g, "Clock");
    assert_eq!(h.direct_subtypes, 2);
    assert!(!h.polymorphic);
    let names: Vec<&str> = h.descendants.iter().map(|d| d.node.name.as_str()).collect();
    assert_eq!(names, ["Fixed", "System"]);
    assert!(h
        .descendants
        .iter()
        .all(|d| d.relation == HierarchyRelation::Implements));
    let system = &h.descendants[1];
    assert!(system.synthesized);
    let meta = system.edge.metadata.as_ref().unwrap();
    assert_eq!(meta["synthesizedBy"], "go-implements");
    assert!(meta["registeredAt"].as_str().unwrap().contains("clock.go"));
}

#[test]
fn marks_an_override_and_names_the_ancestor() {
    let g = hierarchy_fixture();
    let h = build(&g, "Square");
    let draw = h
        .overrides
        .iter()
        .find(|m| m.base_type_name == "Shape")
        .expect("Square.draw against Shape.draw");
    assert_eq!(
        (draw.member_id.as_str(), draw.base_id.as_str()),
        ("Square.draw", "Shape.draw")
    );
    assert_eq!(draw.relation, HierarchyRelation::Extends);
    assert_eq!(h.overrides.len(), 1);
}

#[test]
fn leaves_a_new_member_unmarked() {
    let g = hierarchy_fixture();
    assert!(build(&g, "Tile")
        .overrides
        .iter()
        .all(|m| m.member_id != "Tile.label"));
    // Shape.draw satisfies Drawable.draw, through `implements`.
    let shape = build(&g, "Shape");
    assert_eq!(shape.overrides.len(), 1);
    assert_eq!(shape.overrides[0].relation, HierarchyRelation::Implements);
}

#[test]
fn overrides_can_be_switched_off_without_changing_the_tree() {
    let g = hierarchy_fixture();
    let focus = g.node_by_id("Square").unwrap();
    let with = build_type_hierarchy(&g, &focus, true).unwrap();
    let without = build_type_hierarchy(&g, &focus, false).unwrap();
    assert!(without.overrides.is_empty());
    assert_eq!(without.descendants.len(), with.descendants.len());
    assert_eq!(without.ancestors.len(), with.ancestors.len());
}

#[test]
fn none_without_a_hierarchy() {
    let g = hierarchy_fixture();
    assert!(build_type_hierarchy(&g, &g.node_by_id("Shape.draw").unwrap(), true).is_none());
    let (lone, root) = stub_fan(0);
    assert!(build_type_hierarchy(&lone, &root, true).is_none());
}

#[test]
fn stays_unbounded_under_the_cap() {
    let (g, root) = stub_fan(10);
    let h = build_type_hierarchy(&g, &root, true).unwrap();
    assert_eq!(
        (h.descendants.len(), h.direct_subtypes, h.bounded),
        (10, 10, false)
    );
}

#[test]
fn stops_materialising_rows_past_the_cap_but_keeps_the_direct_count_true() {
    let (g, root) = stub_fan(MAX_DESCENDANTS + 37);
    let h = build_type_hierarchy(&g, &root, true).unwrap();
    assert_eq!(h.descendants.len(), MAX_DESCENDANTS);
    assert_eq!(h.direct_subtypes, MAX_DESCENDANTS + 37);
    assert!(h.bounded);
}
