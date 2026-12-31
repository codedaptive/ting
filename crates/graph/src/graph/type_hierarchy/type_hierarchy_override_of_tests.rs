// codechi:test zit
//! `TypeHierarchy::override_of`: lookup by member id.

use crate::graph::reader::GraphReader;
use crate::graph::test_support::hierarchy_fixture;
use crate::graph::type_hierarchy::build_type_hierarchy;

#[test]
fn finds_a_members_match_by_its_id() {
    let g = hierarchy_fixture();
    let h = build_type_hierarchy(&g, &g.node_by_id("Square").unwrap(), true).unwrap();
    assert_eq!(
        h.override_of("Square.draw").map(|m| m.base_id.as_str()),
        Some("Shape.draw")
    );
    assert!(h.override_of("Shape.area").is_none());
}
