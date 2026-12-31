// codechi:test zut
//! `bracket_error`: a backend error naming the bracket and the reason.

use persistence_kit::StorageError;

use super::bracket_error::bracket_error;

#[test]
fn zut_bracket_error_names_the_bracket_then_the_reason() {
    match bracket_error("with_cold_build", "the build failed") {
        StorageError::BackendError { underlying } => {
            assert_eq!(underlying, "with_cold_build: the build failed")
        }
        other => panic!("expected a backend error, got {other:?}"),
    }
}
