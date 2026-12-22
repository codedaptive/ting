// codechi:test zut
use std::path::{Path, PathBuf};

use super::unnamed_twins::unnamed_twins;
use ::shared::EntryKind::{Directory, File, Other};
use ::shared::UnnamedEntry;

#[test]
fn zut_unnamed_twins_keep_listing_indices_across_skipped_entries() {
    let entries = [
        UnnamedEntry { kind: File, target: None, extension: Some(b"rs".to_vec()), lossy_name: "\u{FFFD}.rs".into() },
        UnnamedEntry { kind: Other, target: None, extension: None, lossy_name: "\u{FFFD}".into() },
        UnnamedEntry { kind: Directory, target: None, extension: None, lossy_name: "\u{FFFD}".into() },
    ];
    assert_eq!(
        unnamed_twins(Path::new(""), Path::new("gen"), &entries)
            .map(|item| (PathBuf::from(item.classification.unwrap()), item.kind))
            .collect::<Vec<_>>(),
        [(PathBuf::from("gen/\u{FFFD}0.rs"), File), (PathBuf::from("gen/\u{FFFD}2"), Directory)]
    );
}
