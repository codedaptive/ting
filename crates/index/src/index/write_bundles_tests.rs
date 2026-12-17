// codechi:test rit
use std::collections::HashMap;
use std::path::Path;

use super::{extract_one, write_bundles, FileBundle};
use ::store::Store;
use ::repo_state::git::temp_dir;

fn bundle(root: &Path, rel: &str, body: &str) -> FileBundle {
    let path = root.join(rel);
    std::fs::write(&path, body).unwrap();
    extract_one(root, rel, &HashMap::new(), 1, &[])
}

#[test]
fn rit_one_bundle_writes_its_rows_and_its_record() {
    let dir = temp_dir("write-bundles-one");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let one = bundle(&dir, "a.rs", "fn a() { b(); }\n");
    let report = write_bundles(&store, std::slice::from_ref(&one)).unwrap();
    assert_eq!(report.nodes, one.nodes.len());
    assert_eq!(report.edges, one.edges.len());
    assert_eq!(report.references, one.references.len());
    assert_eq!(report.files, 1);
    assert_eq!(store.file_by_path("a.rs").unwrap(), one.record);
}

#[test]
fn rit_several_bundles_go_in_one_batch_and_a_bundle_without_a_record_adds_no_file() {
    let dir = temp_dir("write-bundles-many");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let a = bundle(&dir, "a.rs", "fn a() {}\n");
    let b = bundle(&dir, "b.rs", "fn b() {}\nfn c() {}\n");
    let gone = extract_one(&dir, "gone.rs", &HashMap::new(), 1, &[]);
    assert!(gone.record.is_none());
    let report = write_bundles(&store, &[a.clone(), b.clone(), gone]).unwrap();
    assert_eq!(report.nodes, a.nodes.len() + b.nodes.len());
    assert_eq!(report.files, 2);
    let counts = store.counts().unwrap();
    assert_eq!((counts.files, counts.nodes), (2, a.nodes.len() + b.nodes.len()));
}

#[test]
fn rit_nothing_to_write_is_an_empty_report() {
    let dir = temp_dir("write-bundles-none");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let report = write_bundles(&store, &[]).unwrap();
    assert_eq!((report.nodes, report.files), (0, 0));
}
