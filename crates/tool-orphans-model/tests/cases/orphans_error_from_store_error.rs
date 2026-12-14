//! Tests for orphans_error_from_store_error.
use tool_orphans_model::OrphansError;
use graph_data::GraphError;

#[test]
fn conversion_preserves_store_error_and_its_payload() {
    let error = OrphansError::from(GraphError::InvalidRow("schema 2, expected 7".into()));
    assert_eq!(error.to_string(), "schema 2, expected 7");
    assert!(matches!(error, OrphansError::Store(GraphError::InvalidRow(message)) if message == "schema 2, expected 7"));
}
