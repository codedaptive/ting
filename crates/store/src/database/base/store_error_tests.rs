// codechi:test rit
//! `StoreError`: messages and sources.

use std::error::Error;
use std::path::PathBuf;

use persistence_kit::StorageError;
use shared::PROGRAM_NAME;

use crate::database::layered::LayerId;
use crate::database::StoreError;

#[test]
fn overlay_needs_base_display_names_the_path() {
    let error = StoreError::OverlayNeedsBase { path: PathBuf::from("/p/overlay.db") };
    assert!(error.to_string().contains("/p/overlay.db"));
}

#[test]
fn not_an_overlay_display_names_the_path() {
    let error = StoreError::NotAnOverlay { path: PathBuf::from("/p/index.db") };
    assert!(error.to_string().contains("/p/index.db"));
}

#[test]
fn layer_exists_display_names_the_path() {
    let error = StoreError::LayerExists { path: PathBuf::from("/p/existing.db") };
    assert!(error.to_string().contains("/p/existing.db"));
}

#[test]
fn removing_metadata_errors_display_the_key() {
    let mut failures = Vec::new();
    for (case, error, key) in [
        ("reserved", StoreError::ReservedMetadataKey { key: "revision".into() }, "revision"),
        ("overlap", StoreError::MetadataSetAndRemoved { key: "commit".into() }, "commit"),
    ] {
        if !error.to_string().contains(key) { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn pin_by_set_metadata_names_the_remedies() {
    let message = StoreError::PinBySetMetadata.to_string();
    assert!(message.contains("write_batch_pinned"));
    assert!(message.contains("write_batch_with_metadata"));
}

#[test]
fn stale_layer_display_names_the_layer_and_both_revisions() {
    let mut failures = Vec::new();
    for (case, pinned, expected) in [
        ("pinned", Some(73), ["/p/overlay.db", "pinned to base content revision 73", "its base is at 91", "rebuild the overlay"]),
        ("unpinned", None, ["/p/overlay.db", "not pinned to a base content revision", "its base is at 91", "rebuild the overlay"]),
    ] {
        let message = StoreError::StaleLayer { layer: LayerId::new("/p/overlay.db"), pinned, base: 91 }.to_string();
        if !expected.iter().all(|part| message.contains(part)) { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn messages_say_what_failed() {
    let none = StoreError::NoIndex {
        path: PathBuf::from("/p/ccting.db"),
    };
    assert_eq!(none.to_string(), "no index at /p/ccting.db");
    let version = StoreError::SchemaVersion {
        found: 0,
        expected: 1,
    };
    assert!(version
        .to_string()
        .starts_with("index format version 0; this Ting reads version 1"));
    assert!(StoreError::ReadOnly
        .to_string()
        .contains("opened for reading"));
}

#[test]
fn an_unreadable_version_explains_zero_and_offers_no_sync() {
    let message = StoreError::SchemaVersion {
        found: 0,
        expected: 3,
    }
    .to_string();
    assert_eq!(
        message,
        "index format version 0; this Ting reads version 3 (0: no store version could be read: not a Ting index, or unreadable)"
    );
    assert!(!message.contains("sync"));
}

#[test]
fn an_older_index_names_the_sync_remedy() {
    let message = StoreError::SchemaVersion {
        found: 2,
        expected: 3,
    }
    .to_string();
    assert_eq!(
        message,
        format!("index format version 2; this Ting reads version 3; run `{PROGRAM_NAME} sync` to upgrade the index")
    );
}

#[test]
fn version_one_also_names_the_sync_remedy() {
    let message = StoreError::SchemaVersion {
        found: 1,
        expected: 3,
    }
    .to_string();
    assert_eq!(
        message,
        format!("index format version 1; this Ting reads version 3; run `{PROGRAM_NAME} sync` to upgrade the index")
    );
}

#[test]
fn a_newer_index_says_no_remedy_and_no_unread_tail() {
    let message = StoreError::SchemaVersion {
        found: 4,
        expected: 3,
    }
    .to_string();
    assert_eq!(
        message,
        "index format version 4; this Ting reads version 3"
    );
    assert!(!message.contains("sync"));
    assert!(!message.contains("no store version could be read"));
}

#[test]
fn a_kit_error_is_the_source() {
    let err = StoreError::Kit(StorageError::BackendError {
        underlying: "boom".into(),
    });
    assert!(err.source().is_some());
    assert!(StoreError::ReadOnly.source().is_none());
}

#[test]
fn an_unreadable_file_names_its_path_and_reason() {
    let err = StoreError::Unreadable {
        path: PathBuf::from("/p/ccting.db"),
        reason: "Is a directory".into(),
    };
    assert_eq!(
        err.to_string(),
        "cannot read the index at /p/ccting.db: Is a directory"
    );
}
