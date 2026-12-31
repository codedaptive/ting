// codechi:test zit
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use store::layer_file::OverrideCause;
use store::{HideCauses, LayeredStore, StopOutcome, Store, StoreBatch, StoreError};

use crate::rows::{file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn empty_requeue_rejects_layered_reader() {
    let dir = TempDir::new("empty-requeue-reader");
    let path = dir.join("overlay.db");
    let base = Store::open_writer(&dir.index()).unwrap();
    drop(LayeredStore::create(&path, Box::new(base)).unwrap());
    let base = Store::open_reader(&dir.index()).unwrap();
    let reader = LayeredStore::open_reader(&path, Box::new(base)).unwrap().into_store();
    assert!(matches!(
        reader.requeue_parked_references_in_files(&[], &BTreeSet::new(), None),
        Err(StoreError::ReadOnly)
    ));
}

#[test]
fn requeue_in_files() {
    for (layered, selected, stopped) in [
        (false, true, false), (true, true, false),
        (false, true, true), (true, true, true),
        (false, false, false), (true, false, false),
    ] {
        let case = format!("layered={layered} selected={selected} stopped={stopped}");
        let dir = TempDir::new("requeue-in-files");
        let base = Store::open_writer(&dir.index()).unwrap();
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1), node("c", "c", "c.rs", 1)],
            files: &[file("a.rs", "a"), file("b.rs", "b"), file("c.rs", "c")],
            references: &[reference("a", "pkg.first", "a.rs"), reference("b", "pkg.second", "b.rs"), reference("c", "pkg.third", "c.rs")],
            ..Default::default()
        }).unwrap();
        assert_eq!(base.park_references(&base.pending_references_after(0, 10, None).unwrap(), &HideCauses::new()).unwrap(), 3, "{case}");
        let overlay_path = dir.join("overlay.db");
        let store = if layered {
            LayeredStore::create(&overlay_path, Box::new(base)).unwrap().into_store()
        } else {
            base
        };
        let files = if selected { vec!["a.rs".to_string(), "b.rs".to_string()] } else { vec![] };
        let before = store.counts().unwrap();
        assert_eq!(before.pending_references, 0, "{case}");
        let flag = AtomicBool::new(stopped);
        let reach = BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]);
        let result = store.requeue_parked_references_in_files(&files, &reach, Some(&flag)).unwrap();
        if stopped {
            assert_eq!(result, StopOutcome { value: (0, BTreeSet::new()), stopped: true }, "{case}");
            assert_eq!(store.counts().unwrap(), before, "{case}");
            assert_eq!(store.failed_references_named(&["first", "second", "third"]).unwrap().len(), 3, "{case}");
            if layered {
                let overlay = rusqlite::Connection::open(&overlay_path).unwrap();
                let rows: i64 = overlay.query_row("SELECT count(*) FROM unresolved_refs", [], |row| row.get(0)).unwrap();
                assert_eq!(rows, 0, "{case}");
            }
            let resumed = store.requeue_parked_references_in_files(&files, &reach, None).unwrap();
            assert_eq!(resumed, StopOutcome { value: (2, BTreeSet::from(["a.rs".to_string(), "b.rs".to_string()])), stopped: false }, "{case}");
        } else if selected {
            assert_eq!(result, StopOutcome { value: (2, BTreeSet::from(["a.rs".to_string(), "b.rs".to_string()])), stopped: false }, "{case}");
        } else {
            assert_eq!(result, StopOutcome { value: (0, BTreeSet::new()), stopped: false }, "{case}");
        }
        assert_eq!(store.counts().unwrap().pending_references, if selected { 2 } else { 0 }, "{case}");
        assert_eq!(store.failed_references_named(&["first", "second"]).unwrap().len(), if selected { 0 } else { 2 }, "{case}");
        assert_eq!(store.failed_references_named(&["third"]).unwrap().len(), 1, "{case}");
    }
}
