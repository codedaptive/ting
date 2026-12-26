// codechi:test zut
use std::path::{Path, PathBuf};

use super::unnamed_twins::unnamed_twins;
use ::shared::EntryKind::{Directory, File, Other};
use ::shared::UnnamedEntry;

#[test]
fn zut_unnamed_twins_keep_listing_indices_and_pair_raw_paths() {
    let entries = [
        UnnamedEntry { kind: File, target: None, extension: Some(b"rs".to_vec()), lossy_name: "\u{FFFD}.rs".into() },
        UnnamedEntry { kind: Other, target: None, extension: None, lossy_name: "\u{FFFD}".into() },
        UnnamedEntry { kind: Directory, target: None, extension: None, lossy_name: "\u{FFFD}".into() },
    ];
    let matching = [
        (entries[0].clone(), PathBuf::from("gen/raw-file")),
        (entries[1].clone(), PathBuf::from("gen/raw-other")),
        (entries[2].clone(), PathBuf::from("gen/raw-directory")),
    ];
    let mismatched = [
        (entries[2].clone(), PathBuf::from("gen/wrong")),
        (entries[1].clone(), PathBuf::from("gen/raw-other")),
        (entries[2].clone(), PathBuf::from("gen/raw-directory")),
    ];
    for (name, raw, expected) in [
        ("empty", &[][..], vec![None, None]),
        ("paired", &matching[..], vec![Some(PathBuf::from("gen/raw-file")), Some(PathBuf::from("gen/raw-directory"))]),
        ("mismatched", &mismatched[..], vec![None, Some(PathBuf::from("gen/raw-directory"))]),
    ] {
        let twins: Vec<_> = unnamed_twins(Path::new(""), Path::new("gen"), &entries, raw).collect();
        assert_eq!(
            twins.iter().map(|item| (PathBuf::from(item.classification.as_ref().unwrap()), item.kind)).collect::<Vec<_>>(),
            [(PathBuf::from("gen/\u{FFFD}0.rs"), File), (PathBuf::from("gen/\u{FFFD}2"), Directory)],
            "{name}"
        );
        assert_eq!(twins.into_iter().map(|item| item.raw).collect::<Vec<_>>(), expected, "{name}");
    }
}
