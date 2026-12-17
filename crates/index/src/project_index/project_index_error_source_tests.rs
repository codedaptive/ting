// codechi:test rit
use std::error::Error;

use ::store::StoreError;
use crate::ProjectIndexError;

#[test]
fn the_original_store_error_is_the_source() {
    let error = ProjectIndexError {
        error: StoreError::ReadOnly,
        warnings: vec![],
    };
    let source = error.source().unwrap();
    assert!(matches!(
        source.downcast_ref::<StoreError>(),
        Some(StoreError::ReadOnly)
    ));
}
