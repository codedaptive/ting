// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};

use super::paths_to_bring::paths_to_bring;
use ::store::layer_file::HeldPath;

fn files(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries.iter().map(|(path, blob)| (path.to_string(), blob.to_string())).collect()
}

fn held(path: &str, blob: Option<&str>) -> HeldPath {
    HeldPath { path: path.into(), blob_id: blob.map(str::to_string) }
}

#[test]
fn paths_to_bring_names_each_path_whose_blob_at_the_commit_differs_from_the_copy_view() {
    #[rustfmt::skip]
    let rows: [(&str, &[(&str, &str)], &[(&str, &str)], Vec<HeldPath>, &[&str], &[&str]); 13] = [
        ("nothing differs from the parent and nothing is held", &[("a", "1")], &[("a", "1")], vec![], &[], &[]),
        ("a path the commit changed from the parent", &[("a", "2")], &[("a", "1")], vec![], &[], &["a"]),
        ("a path that enters at the commit", &[("a", "1"), ("b", "1")], &[("a", "1")], vec![], &[], &["b"]),
        ("a path that leaves at the commit", &[], &[("a", "1")], vec![], &[], &["a"]),
        ("a held path whose recorded blob is the commit's", &[("a", "2")], &[("a", "1")], vec![held("a", Some("2"))], &[], &[]),
        ("a held path whose recorded blob differs from the commit's", &[("a", "3")], &[("a", "1")], vec![held("a", Some("2"))], &[], &["a"]),
        ("a held path that goes back to the parent's blob", &[("a", "1")], &[("a", "1")], vec![held("a", Some("2"))], &[], &["a"]),
        ("a held path that leaves at the commit", &[], &[], vec![held("a", Some("2"))], &[], &["a"]),
        ("a held path with no recorded blob", &[("a", "2")], &[], vec![held("a", None)], &[], &["a"]),
        ("a tombstoned path still absent", &[], &[("a", "1")], vec![], &["a"], &[]),
        ("a tombstoned path that comes back", &[("a", "1")], &[("a", "1")], vec![], &["a"], &["a"]),
        ("a path neither the copy nor the commit names", &[], &[], vec![], &[], &[]),
        ("several at once, in path order",
            &[("a", "1"), ("c", "9"), ("d", "4")], &[("a", "1"), ("b", "1"), ("c", "1")], vec![held("d", Some("4"))], &[], &["b", "c"]),
    ];
    for (row, commit, parent, held, tombstones, expected) in rows {
        let tombstones: Vec<String> = tombstones.iter().map(|path| path.to_string()).collect();
        let expected: BTreeSet<String> = expected.iter().map(|path| path.to_string()).collect();
        assert_eq!(paths_to_bring(&files(commit), &files(parent), &held, &tombstones), expected, "{row}");
    }
}
