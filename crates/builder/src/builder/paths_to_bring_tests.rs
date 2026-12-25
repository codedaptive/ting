// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};

use super::paths_to_bring::paths_to_bring;
use ::store::layer_file::HeldPath;

type Blobs = &'static [(&'static str, &'static str)];
type Paths = &'static [&'static str];

fn files(entries: Blobs) -> BTreeMap<String, String> {
    entries.iter().map(|(path, blob)| (path.to_string(), blob.to_string())).collect()
}

fn set(paths: Paths) -> BTreeSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

fn held(path: &str, blob: Option<&str>) -> HeldPath {
    HeldPath { path: path.into(), blob_id: blob.map(str::to_string) }
}

#[test]
fn paths_to_bring_returns_the_paths_back_at_the_parent_and_syncs_the_rest_that_differ() {
    #[rustfmt::skip]
    let rows: [(&str, Blobs, Blobs, Vec<HeldPath>, Paths, Paths, Paths, Paths); 23] = [
        ("nothing differs from the parent and nothing is held", &[("a", "1")], &[("a", "1")], vec![], &[], &[], &[], &[]),
        ("a path the commit changed from the parent", &[("a", "2")], &[("a", "1")], vec![], &[], &[], &[], &["a"]),
        ("a path that enters at the commit", &[("a", "1"), ("b", "1")], &[("a", "1")], vec![], &[], &[], &[], &["b"]),
        ("a path that leaves at the commit", &[], &[("a", "1")], vec![], &[], &[], &[], &["a"]),
        ("a held path whose recorded blob is the commit's", &[("a", "2")], &[("a", "1")], vec![held("a", Some("2"))], &[], &[], &[], &[]),
        ("a held path whose recorded blob differs from the commit's", &[("a", "3")], &[("a", "1")], vec![held("a", Some("2"))], &[], &[], &[], &["a"]),
        ("a held path back at the parent's blob leaves the layer", &[("a", "1")], &[("a", "1")], vec![held("a", Some("2"))], &[], &[], &["a"], &[]),
        ("a held path absent from the commit and the parent leaves the layer", &[], &[], vec![held("a", Some("2"))], &[], &[], &["a"], &[]),
        ("a held path with no recorded blob that differs from the parent", &[("a", "2")], &[], vec![held("a", None)], &[], &[], &[], &["a"]),
        ("a held path with no recorded blob at the parent's blob leaves the layer", &[("a", "1")], &[("a", "1")], vec![held("a", None)], &[], &[], &["a"], &[]),
        ("a tombstoned path still absent", &[], &[("a", "1")], vec![], &["a"], &[], &[], &[]),
        ("a tombstoned path back at the parent's blob leaves the layer", &[("a", "1")], &[("a", "1")], vec![], &["a"], &[], &["a"], &[]),
        ("a tombstoned path back with another blob", &[("a", "2")], &[("a", "1")], vec![], &["a"], &[], &[], &["a"]),
        ("a path neither the copy nor the commit names", &[], &[], vec![], &[], &[], &[], &[]),
        ("over a parent whose scope differs: an unchanged blob whose place moved", &[("a", "1")], &[("a", "1")], vec![], &[], &["a"], &[], &["a"]),
        ("over a parent whose scope differs: a changed blob whose place moved", &[("a", "2")], &[("a", "1")], vec![], &[], &["a"], &[], &["a"]),
        ("over a parent whose scope differs: a held path back at the parent's blob whose place moved", &[("a", "1")], &[("a", "1")], vec![held("a", Some("2"))], &[], &["a"], &[], &["a"]),
        ("a path whose place moved but that no side names", &[], &[], vec![], &[], &["a"], &[], &[]),
        ("paths that leave the tree are never brought",
            &[("../x", "2"), ("/abs", "2"), ("a//b", "2")], &[("../x", "1")], vec![held("./y", Some("1"))], &["c/../d"], &[], &[], &[]),
        ("over a parent whose scope differs: a place that moved for one path only", &[("a", "1"), ("b", "1")], &[("a", "1"), ("b", "1")], vec![], &[], &["b"], &[], &["b"]),
        ("a copy: no place moves, unchanged blobs stay", &[("a", "1"), ("b", "1")], &[("a", "1"), ("b", "1")], vec![], &[], &[], &[], &[]),
        ("a copy: only blobs decide", &[("a", "1"), ("b", "2")], &[("a", "1"), ("b", "1")], vec![held("c", Some("3"))], &[], &[], &["c"], &["b"]),
        ("several at once, in path order",
            &[("a", "1"), ("c", "9"), ("d", "4"), ("e", "5")], &[("a", "1"), ("b", "1"), ("c", "1"), ("e", "5")],
            vec![held("d", Some("4")), held("e", Some("6"))], &[], &[], &["e"], &["b", "c"]),
    ];
    for (row, commit, parent, held, tombstones, moved, returning, synced) in rows {
        let tombstones: Vec<String> = tombstones.iter().map(|path| path.to_string()).collect();
        let moved = set(moved);
        let place_moved = |path: &str| moved.contains(path);
        let brought = paths_to_bring(&files(commit), &files(parent), &held, &tombstones, &place_moved);
        assert_eq!(brought, (set(returning), set(synced)), "{row}");
    }
}
