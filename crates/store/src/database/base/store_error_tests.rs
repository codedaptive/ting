// codechi:test zut

use std::error::Error;
use std::path::PathBuf;

use persistence_kit::StorageError;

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
fn incompatible_store_names_the_file_and_both_identities() {
    for (found, text) in [(None, "nothing"), (Some("other".into()), "other")] {
        let error = StoreError::IncompatibleStore {
            path: PathBuf::from("/p/layer.db"),
            expected: "graph".into(),
            found,
        };
        assert_eq!(error.to_string(), format!("incompatible store at /p/layer.db: named graph, records {text}"));
    }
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
    let pending = StoreError::NotCheckpointed { path: PathBuf::from("/p/graph.db") };
    assert_eq!(pending.to_string(), "the write-ahead log of /p/graph.db was not checkpointed");
    let replaced = StoreError::RegistryReplaced { path: PathBuf::from("/p/ccting-graphs.db") };
    assert_eq!(replaced.to_string(), "the graph registry at /p/ccting-graphs.db was removed or replaced while open");
    let unsettled = StoreError::RegistryUnsettled { tries: 3 };
    assert_eq!(unsettled.to_string(), "the graph registry changed during each of 3 reads");
    let missing = StoreError::NotInRegistry { what: "graph 7".into() };
    assert_eq!(missing.to_string(), "the graph registry records no graph 7");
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
fn an_older_index_names_both_formats_and_no_remedy() {
    let mut failures = Vec::new();
    for (found, expected) in [
        (1, "index format version 1; this Ting reads version 3"),
        (2, "index format version 2; this Ting reads version 3"),
    ] {
        let message = StoreError::SchemaVersion { found, expected: 3 }.to_string();
        if message != expected || message.contains("sync") {
            failures.push((found, message));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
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
