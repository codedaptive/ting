// codechi:test zit
use persistence_kit::StorageError;

use super::kit_open_error::kit_open_error;
use super::kit_refusal_fixtures::{backend, unavailable, ADMISSION_REFUSAL, EE_KEY_REFUSAL};
use crate::database::StoreError;
use crate::test_dir::TestDir;

#[test]
fn a_key_refusal_on_a_nonempty_readable_file_is_not_a_database_and_keeps_the_kit_text() {
    let dir = TestDir::new("kit-open-error-foreign");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    for (refusal, text) in [
        (backend(EE_KEY_REFUSAL), EE_KEY_REFUSAL),
        (unavailable(ADMISSION_REFUSAL), ADMISSION_REFUSAL),
    ] {
        let error = kit_open_error(refusal, &path);
        assert!(error.is_not_a_database(), "{text}");
        let StoreError::Kit(StorageError::BackendError { underlying }) = error else {
            panic!("expected a Kit backend error, got {error:?}");
        };
        assert!(underlying.contains(text), "{underlying}");
    }
}

#[test]
fn a_key_refusal_on_an_empty_file_is_the_kit_error_unchanged() {
    let dir = TestDir::new("kit-open-error-empty");
    let path = dir.join("empty");
    std::fs::write(&path, b"").unwrap();
    let error = kit_open_error(backend(EE_KEY_REFUSAL), &path);
    assert!(!error.is_not_a_database());
    let StoreError::Kit(kit) = error else {
        panic!("expected a Kit error, got {error:?}");
    };
    assert_eq!(kit, backend(EE_KEY_REFUSAL));
}

#[test]
fn another_backend_error_on_a_nonempty_file_is_the_kit_error_unchanged() {
    let dir = TestDir::new("kit-open-error-other");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    let error = kit_open_error(backend("sqlite open: disk I/O error"), &path);
    assert!(!error.is_not_a_database());
    let StoreError::Kit(kit) = error else {
        panic!("expected a Kit error, got {error:?}");
    };
    assert_eq!(kit, backend("sqlite open: disk I/O error"));
}
