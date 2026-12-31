// codechi:test rit
use ::store::StoreError;
use crate::ProjectIndexError;

#[test]
fn display_keeps_the_store_message_and_exposes_warnings_separately() {
    let error = ProjectIndexError {
        error: StoreError::ReadOnly,
        warnings: vec!["sidecar warning".into()],
    };
    assert_eq!(error.to_string(), StoreError::ReadOnly.to_string());
    assert_eq!(error.warnings, ["sidecar warning"]);
}
