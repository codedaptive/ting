// codechi:test zit
use std::collections::BTreeSet;
use std::ops::ControlFlow;

use ::resolve::synthesis::{refresh_layer_synthesis, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::{node, TempStore};
use ::shared::{Edge, EdgeKind, Language, NodeKind, Provenance};
use ::store::{LayeredStore, Store, StoreBatch};

#[test]
fn zit_refresh_layer_synthesis_checks_stop_only_when_own_key_is_pending() {
    for (key, stop, expected, expected_key, calls) in [
        ("1", ControlFlow::Break(()), ControlFlow::Break(()), "1", 1),
        ("1", ControlFlow::Continue(()), ControlFlow::Continue(Some(0)), "0", 1),
        ("0", ControlFlow::Break(()), ControlFlow::Continue(None), "0", 0),
    ] {
        let t = TempStore::new("layer-synthesis-stop");
        let nodes = [
            node("source", NodeKind::Function, "source", "source", "a.ts", Language::Typescript, 1),
            node("target", NodeKind::Function, "target", "target", "a.ts", Language::Typescript, 2),
        ];
        t.store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        t.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", 1).unwrap();
        let base = Store::open_writer(t.store.path()).unwrap();
        let layer = LayeredStore::create(&t.root().join("layer.db"), Box::new(base)).unwrap().into_store();
        let edge = Edge {
            source: "source".into(),
            target: "target".into(),
            kind: EdgeKind::Calls,
            metadata: serde_json::json!({"synthesizedBy": "test"}).as_object().cloned(),
            line: Some(1),
            column: None,
            provenance: Some(Provenance::Heuristic),
        };
        layer.replace_synthesized_edges(&[edge], &["a.ts"]).unwrap();
        layer.set_metadata(SYNTHESIS_PENDING_KEY, key, 1).unwrap();
        let before = layer.edges_out("source", &[EdgeKind::Calls]).unwrap();
        assert_eq!(before.len(), 1);
        let ctx = StoreContext::new(&layer, t.root());
        let mut called = 0;
        let result = refresh_layer_synthesis(&layer, &ctx, 2, &BTreeSet::new(), &mut || {
            called += 1;
            stop
        }).unwrap();
        assert_eq!(result, expected, "key {key}, stop {stop:?}");
        assert_eq!(called, calls);
        assert_eq!(layer.own_metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some(expected_key));
        if stop.is_break() {
            assert_eq!(layer.edges_out("source", &[EdgeKind::Calls]).unwrap(), before);
        }
    }
}
