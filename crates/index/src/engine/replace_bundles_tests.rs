// codechi:test rit
use std::collections::HashMap;

use super::engine_test_support::{built, put};
use super::replace_bundles::replace_bundles;
use crate::extract_one;

#[test]
fn rit_every_bundles_old_rows_go_and_its_new_ones_are_written_together() {
    let (root, store) = built("replace-bundles", &[("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]);
    let before = store.counts().unwrap().nodes;
    let a_before = store.nodes_by_file("a.rs").unwrap().len();
    put(&root, "a.rs", "\npub fn a2() {}\n");
    put(&root, "c.rs", "pub fn c() {}\n");
    let bundles: Vec<_> = ["a.rs", "c.rs"].iter().map(|p| extract_one(&root, p, &HashMap::new(), 2, &[])).collect();
    let report = replace_bundles(&store, &bundles).unwrap();
    assert!(a_before >= 2, "a.rs's file and function nodes");
    assert_eq!(report.deleted_nodes, a_before, "c.rs had nothing to delete");
    assert_eq!(report.written.files, 2);
    let names: Vec<String> = store.nodes_by_file("a.rs").unwrap().into_iter().map(|n| n.name).collect();
    assert!(names.contains(&"a2".to_string()) && !names.contains(&"a".to_string()), "{names:?}");
    assert_eq!(store.counts().unwrap().nodes, before - a_before + bundles.iter().map(|b| b.nodes.len()).sum::<usize>());
}

#[test]
fn rit_a_bundle_without_a_record_still_clears_its_file() {
    let (root, store) = built("replace-bundles-gone", &[("a.rs", "pub fn a() {}\n")]);
    put(&root, "a.rs", "");
    let gone = extract_one(&root, "a.rs", &HashMap::new(), 2, &[]);
    assert!(gone.record.is_none());
    replace_bundles(&store, &[gone]).unwrap();
    assert!(store.nodes_by_file("a.rs").unwrap().is_empty());
    assert_eq!(store.file_by_path("a.rs").unwrap(), None);
}
