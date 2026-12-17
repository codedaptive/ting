// codechi:test zit
//! `kit_open_error`: the EE Kit's key refusal on a foreign file reads as NOTADB; every other error passes through.

use persistence_kit::StorageError;

use super::kit_open_error::kit_open_error;
use crate::database::StoreError;
use crate::test_dir::TestDir;

const EE_KEY_REFUSAL: &str = "the estate key at /x/db.key cannot be read and no usable backup was found at /h/b (missing). MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to /x/db.key from your own copy, or restore the backup to /h/b, then start again.";

fn backend(text: &str) -> StorageError {
    StorageError::BackendError {
        underlying: text.into(),
    }
}

#[test]
fn a_key_refusal_on_a_nonempty_readable_file_is_not_a_database_and_keeps_the_kit_text() {
    let dir = TestDir::new("kit-open-error-foreign");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    let error = kit_open_error(backend(EE_KEY_REFUSAL), &path);
    assert!(error.is_not_a_database());
    let StoreError::Kit(StorageError::BackendError { underlying }) = error else {
        panic!("expected a Kit backend error, got {error:?}");
    };
    assert!(underlying.contains(EE_KEY_REFUSAL), "{underlying}");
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
