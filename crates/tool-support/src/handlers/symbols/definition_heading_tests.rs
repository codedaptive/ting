// codechi:test rit
use ::shared::NodeKind;
use crate::handlers::test_graph::symbol;

use super::definition_heading::definition_heading;

#[test]
fn the_heading_is_the_first_nodes_qualified_name_kind_and_place() {
    let head = ::shared::Node {
        qualified_name: "Store::insert".into(),
        ..symbol("a", NodeKind::Method, "insert", "src/store.rs", 44)
    };
    let other = symbol("b", NodeKind::Method, "insert", "src/store.rs", 90);
    assert_eq!(
        definition_heading(&[head, other]),
        "**Store::insert** (method) — src/store.rs:44"
    );
    assert_eq!(definition_heading(&[]), "");
}
