// codechi:test zit
use std::sync::atomic::AtomicBool;

use store::{HideCauses, StopOutcome, Store, StoreBatch};

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn replace_edges_stop() {
    for (case, flag) in [("none", None), ("false", Some(false)), ("true", Some(true))] {
        let dir = TempDir::new("replace-edges-stop");
        let store = Store::open_writer(&dir.index()).unwrap();
        let nodes = [node("a", "source", "a.rs", 1), node("b", "target", "b.rs", 1)];
        let edges = [call("a", "b", Some(1)), call("a", "b", Some(2))];
        store.write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &[file("a.rs", "a"), file("b.rs", "b")],
            ..Default::default()
        }).unwrap();
        let found = store.resolution_edges_by_target_name(&["target"], 10, None).unwrap();
        assert_eq!(found.len(), 2, "{case}");
        let ids: Vec<_> = found.iter().map(|row| row.edge_id).collect();
        let references = [reference("a", "first", "a.rs"), reference("a", "second", "a.rs")];
        let before = store.counts().unwrap();
        assert_eq!((before.edges, before.pending_references), (2, 0), "{case}");
        let stop = flag.map(AtomicBool::new);
        let result = store.replace_edges_with_references_with_stop(&ids, &references, &HideCauses::new(), stop.as_ref()).unwrap();
        if flag == Some(true) {
            assert_eq!(result, StopOutcome { value: 0, stopped: true }, "{case}");
            assert_eq!(store.counts().unwrap(), before, "{case}");
            assert_eq!(store.resolution_edges_by_target_name(&["target"], 10, None).unwrap(), found, "{case}");
            assert!(store.pending_references_after(0, 10, None).unwrap().is_empty(), "{case}");
            let resumed = store.replace_edges_with_references_with_stop(&ids, &references, &HideCauses::new(), None).unwrap();
            assert_eq!(resumed, StopOutcome { value: 2, stopped: false }, "{case}");
        } else {
            assert_eq!(result, StopOutcome { value: 2, stopped: false }, "{case}");
        }
        let counts = store.counts().unwrap();
        assert_eq!((counts.edges, counts.pending_references), (0, 2), "{case}");
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.iter().map(|row| row.reference_name.as_str()).collect::<Vec<_>>(), ["first", "second"], "{case}");
    }
}
