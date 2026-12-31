// codechi:test rit
//! Tests for orphans_error_from_store_error.
use super::OrphansError;
use store::StoreError;

#[test]
fn conversion_preserves_store_error_and_its_payload() {
    let error = OrphansError::from(StoreError::SchemaVersion { found: 2, expected: 7 });
    assert!(matches!(error, OrphansError::Store(StoreError::SchemaVersion { found: 2, expected: 7 })));
}
