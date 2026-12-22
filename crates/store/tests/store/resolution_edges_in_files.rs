// codechi:test zit
use shared::{EdgeKind, Language, Provenance};
use store::{LayeredStore, Store, StoreBatch, StoreError};

use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;

#[test]
fn empty_resolution_edges_reject_stale_layer() {
    let dir = TempDir::new("empty-resolution-edges-stale");
    let base = Store::open_writer(&dir.index()).unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    Store::open_writer(&dir.index()).unwrap().write_batch(&StoreBatch {
        files: &[file("later.rs", "later")],
        ..Default::default()
    }).unwrap();
    assert!(matches!(
        layer.resolution_edges_by_source_files(&[]),
        Err(StoreError::StaleLayer { .. })
    ));
}

#[test]
fn resolution_edges_in_files() {
    for (layered, selected) in [(false, true), (true, true), (false, false), (true, false)] {
        let dir = TempDir::new("resolution-edges-in-files");
        let base = Store::open_writer(&dir.index()).unwrap();
        let mut contains = call("a", "contains", Some(3));
        contains.kind = EdgeKind::Contains;
        let mut heuristic = call("a", "heuristic", Some(4));
        heuristic.provenance = Some(Provenance::Heuristic);
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "a", "a.rs", 1), node("c", "c", "c.rs", 1)],
            files: &[file("a.rs", "a"), file("c.rs", "c")],
            edges: &[call("a", "first", Some(1)), call("c", "third", Some(2)), contains, heuristic],
            ..Default::default()
        }).unwrap();
        let store = if layered {
            LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store()
        } else {
            base
        };
        let mut b = node("b", "b", "b.py", 1);
        b.language = Language::Python;
        let mut b_file = file("b.py", "b");
        b_file.language = Language::Python;
        store.write_batch(&StoreBatch {
            nodes: &[b], files: &[b_file], edges: &[call("b", "second", Some(5))],
            ..Default::default()
        }).unwrap();
        let files = if selected { vec!["a.rs".to_string(), "b.py".to_string()] } else { vec![] };
        let mut actual: Vec<_> = store.resolution_edges_by_source_files(&files).unwrap().into_iter()
            .map(|row| (row.source_file_path, row.edge.target, row.edge.kind, row.source_language, row.edge_id))
            .collect();
        actual.sort_by(|a, b| a.0.cmp(&b.0));
        let expected = if selected {
            vec![
                ("a.rs".into(), "first".into(), EdgeKind::Calls, Language::Rust, 1),
                ("b.py".into(), "second".into(), EdgeKind::Calls, Language::Python, if layered { (1_i64 << 40) + 1 } else { 5 }),
            ]
        } else { vec![] };
        assert_eq!(actual, expected, "layered={layered} selected={selected}");
    }
}
