// codechi:test zit
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use shared::Language;
use store::{HideCauses, StopOutcome, Store, StoreBatch};

use crate::rows::{file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn requeue_by_language_stop() {
    for (case, flag) in [("none", None), ("false", Some(false)), ("true", Some(true))] {
        let dir = TempDir::new("requeue-by-language-stop");
        let store = Store::open_writer(&dir.index()).unwrap();
        let nodes = [node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1)];
        let references = [reference("a", "pkg.first", "a.rs"), reference("b", "pkg.second", "b.rs")];
        store.write_batch(&StoreBatch {
            nodes: &nodes,
            files: &[file("a.rs", "a"), file("b.rs", "b")],
            references: &references,
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending, &HideCauses::new()).unwrap(), 2, "{case}");
        let before = store.counts().unwrap();
        assert_eq!(before.pending_references, 0, "{case}");
        let stop = flag.map(AtomicBool::new);
        let result = store.requeue_parked_references_by_language_with_stop(Language::Rust, None, &BTreeSet::new(), stop.as_ref()).unwrap();
        if flag == Some(true) {
            assert_eq!(result, StopOutcome { value: (0, BTreeSet::new()), stopped: true }, "{case}");
            assert_eq!(store.counts().unwrap(), before, "{case}");
            assert_eq!(store.failed_references_named(&["first", "second"]).unwrap().len(), 2, "{case}");
            let resumed = store.requeue_parked_references_by_language_with_stop(Language::Rust, None, &BTreeSet::new(), None).unwrap();
            assert_eq!(resumed, StopOutcome { value: (2, BTreeSet::from(["a.rs".to_string(), "b.rs".to_string()])), stopped: false }, "{case}");
        } else {
            assert_eq!(result, StopOutcome { value: (2, BTreeSet::from(["a.rs".to_string(), "b.rs".to_string()])), stopped: false }, "{case}");
        }
        assert_eq!(store.counts().unwrap().pending_references, 2, "{case}");
        assert_eq!(store.failed_references_named(&["first", "second"]).unwrap().len(), 0, "{case}");
    }
}
