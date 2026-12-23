// codechi:test zit
mod integration {
    use std::sync::atomic::AtomicBool;
    use shared::EdgeKind;
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{EdgeKey, EdgeReads, LayeredStore, ReferenceReads, ReferenceWrites, StoreBatch};

    #[test]
    fn zit_layered_replace_edges_by_key_with_references_rolls_back_on_stop() {
        for (stopped, public_path) in [(true, false), (false, false), (true, true)] {
            let (dir, base) = writer("layered-replace-keys-stop");
            let base_edge = edge("a", "b", EdgeKind::Calls, Some(1));
            let own_edge = edge("a", "b", EdgeKind::Calls, Some(2));
            base.write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1)],
                files: &[file("a.ts", "a"), file("b.ts", "b")],
                edges: &[base_edge.clone()], ..Default::default()
            }).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            layer.overlay.write_batch(&StoreBatch { edges: &[own_edge.clone()], ..Default::default() }).unwrap();
            let keys = [EdgeKey::from(&own_edge), EdgeKey::from(&base_edge)];
            let refs = [reference("a", "new", "a.ts")];
            layer.shadowed_reads().unwrap();
            let flag = AtomicBool::new(stopped);
            let result = if public_path {
                layer.replace_edges_by_key_with_references_with_stop(&keys, &refs, Some(&flag)).unwrap()
            } else {
                layer.layered_replace_edges_by_key_with_references(&keys, &refs, Some(&flag)).unwrap()
            };
            assert_eq!((result.value, result.stopped), if stopped { (0, true) } else { (2, false) });
            let edges = layer.edges_out("a", &[]).unwrap();
            let pending = layer.pending_references_after(0, 10, None).unwrap();
            let overrides = layer.overlay.rows().query_projected("edge_overrides", &["source"], None, &[], None, None).unwrap();
            if stopped {
                assert_eq!(edges.len(), 2);
                assert!(edges.contains(&base_edge));
                assert!(edges.contains(&own_edge));
                assert!(pending.is_empty());
                assert!(overrides.is_empty());
            } else {
                assert!(edges.is_empty());
                assert_eq!(pending.len(), 1);
                assert_eq!(pending[0].reference_name, "new");
            }
            let got = layer.shadowed_reads().unwrap();
            let want = layer.unpinned_shadow().unwrap();
            assert_eq!(got.paths, want.paths);
            assert_eq!(got.stat_paths, want.stat_paths);
            assert_eq!(got.node_ids, want.node_ids);
            assert_eq!(got.replaced_ids, want.replaced_ids);
            assert_eq!(got.edge_overrides, want.edge_overrides);
            assert_eq!(got.reference_overrides, want.reference_overrides);
            assert_eq!(got.in_place, want.in_place);
            let ids = |rows: &[shared::Node]| {
                let mut ids: Vec<_> = rows.iter().map(|r| (r.id.clone(), r.file_path.clone())).collect();
                ids.sort();
                ids
            };
            assert_eq!(ids(&got.nodes), ids(&want.nodes));
            assert_eq!(ids(&got.replaced), ids(&want.replaced));
        }
    }
}
