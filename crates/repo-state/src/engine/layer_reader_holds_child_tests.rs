// codechi:test zut
use std::path::Path;

use super::layer_reader::LayerReader;
use super::layer_reader_tests::memory;
use super::{HeldVerdict, SparseNotRead};
use ::shared::EntryKind;

#[test]
fn holds_child_uses_file_and_folder_verdicts() {
    let root = Path::new("/holds-child/top");
    let disk = memory(root, &[]);
    let commit = memory(root, &[]);
    let held = |path: &str| match path {
        "src/file" | "src/held/" | "src/out" => HeldVerdict::Held,
        _ => HeldVerdict::NotHeld,
    };
    let reader = LayerReader { disk: &disk, commit: &commit, root, held: &held, held_prefixes: &|_| None };
    for (rel, name, kind, expected) in [
        ("src", "file", EntryKind::File, true),
        ("src", "held", EntryKind::Directory, true),
        ("src", "out", EntryKind::Directory, false),
    ] {
        assert_eq!(reader.holds_child(rel, name, kind), Ok(expected), "{rel}/{name}");
    }
}

#[test]
fn holds_child_unknown_disk_is_not_read() {
    let root = Path::new("/holds-child-unknown/top");
    let source = memory(root, &[]);
    let reader = LayerReader { disk: &source, commit: &source, root,
        held: &|_| HeldVerdict::Unknown, held_prefixes: &|_| None };
    for kind in [EntryKind::File, EntryKind::Directory] {
        assert_eq!(reader.holds_child("src", "unknown", kind), Err(SparseNotRead), "{kind:?}");
    }
}
