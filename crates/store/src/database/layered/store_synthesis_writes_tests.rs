// codechi:test zit
mod integration {
    use ::shared::EdgeKind;
    use serde_json::json;
    use crate::database::test_store::{edge, seeded};
    use crate::SynthesisWrites;

    #[test]
    fn zit_replace_synthesized_edges_writes_edges_and_indexed_inputs() {
        let (_dir, store) = seeded("layer-synthesis-write");
        let writer: &dyn SynthesisWrites = &store;
        let mut synthesized = edge("a1", "b1", EdgeKind::References, Some(12));
        synthesized.metadata = Some(json!({"synthesizedBy": "test"}).as_object().unwrap().clone());
        let report = writer.replace_synthesized_edges(&[synthesized], &["a.ts", "missing.ts"]).unwrap();
        assert_eq!((report.removed_edges, report.inserted_edges, report.duplicate_edges, report.inputs), (0, 1, 0, 1));
        let edges = store.edges_out("a1", &[EdgeKind::References]).unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].target, "b1");
        assert!(store.was_synthesis_input("a.ts").unwrap());
        assert!(!store.was_synthesis_input("missing.ts").unwrap());
    }
}
