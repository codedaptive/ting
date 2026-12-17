// codechi:test zit
use serde_json::{json, Map};

use ::shared::EdgeKind;
use crate::handlers::test_graph::edge;

use super::edge_label::edge_label;

#[test]
fn a_call_has_no_label_and_other_kinds_have_the_forks() {
    let label = |kind| edge_label(&edge("a", "b", kind));
    assert_eq!(label(EdgeKind::Calls), None);
    assert_eq!(
        label(EdgeKind::Instantiates).as_deref(),
        Some("instantiation")
    );
    assert_eq!(label(EdgeKind::Imports).as_deref(), Some("import"));
    assert_eq!(label(EdgeKind::References).as_deref(), Some("reference"));
    assert_eq!(label(EdgeKind::Navigates).as_deref(), Some("navigates"));
}

#[test]
fn a_function_passed_as_a_value_is_a_callback_registration() {
    let mut metadata = Map::new();
    metadata.insert("fnRef".into(), json!(true));
    let mut by_value = edge("a", "b", EdgeKind::References);
    by_value.metadata = Some(metadata);
    assert_eq!(
        edge_label(&by_value).as_deref(),
        Some("callback registration")
    );
}
