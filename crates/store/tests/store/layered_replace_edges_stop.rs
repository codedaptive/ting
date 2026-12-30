// codechi:test zit
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use store::layer_file::OverrideCause;
use store::{CountReads, EdgeKey, FileWrites, HideCauses, LayeredStore, ReferenceReads, ReferenceWrites, StopOutcome, Store, StoreBatch};

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn layered_replace_edges_stop() {
    for (case, flag) in [("none", None), ("false", Some(false)), ("true", Some(true))] {
        let dir = TempDir::new("layered-replace-edges-stop");
        let base = Store::open_writer(&dir.index()).unwrap();
        let nodes = [node("a", "source", "a.rs", 1), node("b", "target", "b.rs", 1)];
        let edges = [call("a", "b", Some(1)), call("a", "b", Some(2))];
        base.write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges[..1],
            files: &[file("a.rs", "a"), file("b.rs", "b")],
            ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch { edges: &edges[1..], ..Default::default() }).unwrap();
        let keys = [EdgeKey::from(&edges[0]), EdgeKey::from(&edges[1])];
        let causes: HideCauses<EdgeKey> = keys.iter().map(|key| (key.clone(), BTreeSet::from([OverrideCause::Name("target".into())]))).collect();
        let references = [reference("a", "first", "a.rs"), reference("a", "second", "a.rs")];
        let before = layer.counts().unwrap();
        assert_eq!((before.edges, before.pending_references), (2, 0), "{case}");
        let stop = flag.map(AtomicBool::new);
        let result = <LayeredStore as ReferenceWrites>::replace_edges_by_key_with_references_with_stop(&layer, &keys, &references, &causes, stop.as_ref()).unwrap();
        if flag == Some(true) {
            assert_eq!(result, StopOutcome { value: 0, stopped: true }, "{case}");
            assert_eq!(layer.counts().unwrap(), before, "{case}");
            assert!(layer.pending_references_after(0, 10, None).unwrap().is_empty(), "{case}");
            let resumed = <LayeredStore as ReferenceWrites>::replace_edges_by_key_with_references_with_stop(&layer, &keys, &references, &causes, None).unwrap();
            assert_eq!(resumed, StopOutcome { value: 2, stopped: false }, "{case}");
        } else {
            assert_eq!(result, StopOutcome { value: 2, stopped: false }, "{case}");
        }
        let counts = layer.counts().unwrap();
        assert_eq!((counts.edges, counts.pending_references), (0, 2), "{case}");
        let pending = layer.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.iter().map(|row| row.reference_name.as_str()).collect::<Vec<_>>(), ["first", "second"], "{case}");
    }
}
