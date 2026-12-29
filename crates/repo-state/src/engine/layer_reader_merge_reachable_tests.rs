// codechi:test zut
use std::path::Path;
use std::sync::Mutex;
use ::shared::{DirEntry, EntryKind};
use super::layer_reader::LayerReader;
use super::layer_reader_held_descendant_tests::RecordingSource;
use super::layer_reader_tests::memory;
use super::{HeldVerdict, SparseNotRead};

#[test]
fn merge_reachable_keeps_only_reachable_or_committed_children() {
    let root = ::shared::git::canonical_path(Path::new("/merge-reachable/top"));
    let inner = memory(&root, &[("top/out/child/present", "x")]);
    for (prefix, commit, expected) in [
        (Some("out/child/present"), vec![], vec![EntryKind::Directory]),
        (None, vec![], vec![]),
        (Some("out/child/present"), vec![EntryKind::File], vec![EntryKind::File]),
    ] {
        let disk = RecordingSource { inner: &inner, calls: Mutex::new(vec![]), fail: None, fail_list: false };
        let prefixes = |_: &str| prefix.map(|p| vec![p.to_owned()]);
        let reader = LayerReader { disk: &disk, commit: &inner, root: &root, held: &|_| HeldVerdict::NotHeld, held_prefixes: &prefixes };
        let entry = |kind| DirEntry { name: "child".into(), kind };
        let result = reader.merge_reachable(&root.join("out"), "out", vec![entry(EntryKind::Directory)], commit.into_iter().map(entry).collect());
        assert_eq!(result, Ok(expected.into_iter().map(entry).collect()));
        assert!(disk.calls.lock().unwrap().iter().all(|(op, _)| *op != "list" && *op != "unnamed"));
    }
}

#[test]
fn merge_reachable_unknown_disk_children_are_not_read() {
    let root = ::shared::git::canonical_path(Path::new("/merge-unknown/top"));
    let source = memory(&root, &[]);
    let reader = LayerReader { disk: &source, commit: &source, root: &root,
        held: &|_| HeldVerdict::Unknown, held_prefixes: &|_| None };
    for kind in [EntryKind::File, EntryKind::Directory] {
        let entry = DirEntry { name: "unknown".into(), kind };
        assert_eq!(reader.merge_reachable(&root.join("out"), "out", vec![entry], vec![]), Err(SparseNotRead), "{kind:?}");
    }
}
