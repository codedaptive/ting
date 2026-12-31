// codechi:test zit
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use shared::Language;
use store::layer_file::OverrideCause;
use store::{CountReads, HideCauses, LayeredStore, ReferenceReads, ReferenceWrites, StopOutcome, Store, StoreBatch};

use crate::rows::{file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn layered_requeue_by_language_stop() {
    for (case, flag) in [("none", None), ("false", Some(false)), ("true", Some(true))] {
        let dir = TempDir::new("layered-requeue-language-stop");
        let base = Store::open_writer(&dir.index()).unwrap();
        let nodes = [node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1)];
        let references = [reference("a", "pkg.first", "a.rs"), reference("b", "pkg.second", "b.rs")];
        base.write_batch(&StoreBatch {
            nodes: &nodes,
            files: &[file("a.rs", "a"), file("b.rs", "b")],
            references: &references,
            ..Default::default()
        }).unwrap();
        let pending = base.pending_references_after(0, 10, None).unwrap();
        assert_eq!(base.park_references(&pending, &HideCauses::new()).unwrap(), 2, "{case}");
        let overlay_path = dir.join("overlay.db");
        let layer = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
        let before = layer.counts().unwrap();
        assert_eq!(before.pending_references, 0, "{case}");
        let stop = flag.map(AtomicBool::new);
        let reach = BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]);
        let result = <LayeredStore as ReferenceWrites>::requeue_parked_references_by_language_with_stop(&layer, Language::Rust, None, &reach, stop.as_ref()).unwrap();
        if flag == Some(true) {
            assert_eq!(result, StopOutcome { value: (0, BTreeSet::new()), stopped: true }, "{case}");
            assert_eq!(layer.counts().unwrap(), before, "{case}");
            assert_eq!(layer.failed_references_named(&["first", "second"]).unwrap().len(), 2, "{case}");
            let overlay = rusqlite::Connection::open(&overlay_path).unwrap();
            let rows: i64 = overlay.query_row("SELECT count(*) FROM unresolved_refs", [], |row| row.get(0)).unwrap();
            assert_eq!(rows, 0, "{case}: overlay copied no references");
            let resumed = <LayeredStore as ReferenceWrites>::requeue_parked_references_by_language_with_stop(&layer, Language::Rust, None, &reach, None).unwrap();
            assert_eq!(resumed, StopOutcome { value: (2, BTreeSet::from(["a.rs".to_string(), "b.rs".to_string()])), stopped: false }, "{case}");
        } else {
            assert_eq!(result, StopOutcome { value: (2, BTreeSet::from(["a.rs".to_string(), "b.rs".to_string()])), stopped: false }, "{case}");
        }
        assert_eq!(layer.counts().unwrap().pending_references, 2, "{case}");
        assert_eq!(layer.failed_references_named(&["first", "second"]).unwrap().len(), 0, "{case}");
    }
}
