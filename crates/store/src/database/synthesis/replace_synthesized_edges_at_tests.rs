// codechi:test zit
mod integration {
    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, writer};
    use crate::{LayeredStore, StoreBatch, SynthesisReplaceReport};

    #[test]
    fn zit_replace_synthesized_edges_at_scopes_edges_and_inputs() {
        for layered in [false, true] {
            let (dir, base) = writer("scoped-synthesis");
            let files = [file("a.ts", "a"), file("b.ts", "b"), file("c.ts", "c"), file("d.ts", "d")];
            let nodes = [node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1), node("c", "c", "c.ts", 1), node("d", "d", "d.ts", 1)];
            let mut initial = [edge("a", "b", EdgeKind::Calls, Some(1)), edge("b", "a", EdgeKind::Calls, Some(2)), edge("c", "d", EdgeKind::Calls, Some(3)), edge("d", "c", EdgeKind::Calls, Some(4)), edge("a", "b", EdgeKind::Calls, Some(5))];
            for value in &mut initial[..4] {
                value.metadata = serde_json::json!({"synthesizedBy":"t"}).as_object().cloned();
            }
            initial[2].metadata = serde_json::json!({"synthesizedBy":"t", "registeredAt":"a.ts:3"}).as_object().cloned();
            base.write_batch(&StoreBatch { files: &files, nodes: &nodes, ..Default::default() }).unwrap();
            if layered {
                base.write_batch(&StoreBatch { edges: &initial, ..Default::default() }).unwrap();
            }
            let store = if layered {
                let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
                layer.overlay.write_batch(&StoreBatch { files: &files[..2], ..Default::default() }).unwrap();
                layer.overlay.replace_synthesized_edges(&[], &["a.ts", "b.ts"]).unwrap();
                layer.into_store()
            } else {
                base.replace_synthesized_edges(&[], &["a.ts", "b.ts"]).unwrap();
                base
            };
            if !layered {
                store.write_batch(&StoreBatch { edges: &initial, ..Default::default() }).unwrap();
            }
            let mut own = edge("a", "b", EdgeKind::Calls, Some(7));
            own.metadata = serde_json::json!({"synthesizedBy":"t"}).as_object().cloned();
            store.write_batch(&StoreBatch { edges: &[own], ..Default::default() }).unwrap();
            let new = edge("a", "b", EdgeKind::Calls, Some(6));
            let report = store.replace_synthesized_edges_at(&["a.ts"], &[new.clone(), initial[4].clone()], &[]).unwrap();
            assert_eq!(report, SynthesisReplaceReport { removed_edges: 3, inserted_edges: 1, duplicate_edges: 1, inputs: 0 }, "layered={layered}");
            let mut shown = store.edges_of_kind(&[]).unwrap();
            shown.sort_by_key(|e| e.line);
            assert_eq!(shown, [initial[2].clone(), initial[3].clone(), initial[4].clone(), new], "layered={layered}");
            assert!(!store.was_synthesis_input("a.ts").unwrap(), "layered={layered}");
            assert!(store.was_synthesis_input("b.ts").unwrap(), "layered={layered}");
            let report = store.replace_synthesized_edges_at(&["a.ts"], &[], &["a.ts"]).unwrap();
            assert_eq!(report.inputs, 1, "layered={layered}");
            assert!(store.was_synthesis_input("a.ts").unwrap(), "layered={layered}");
            assert!(store.was_synthesis_input("b.ts").unwrap(), "layered={layered}");
        }
    }
}
