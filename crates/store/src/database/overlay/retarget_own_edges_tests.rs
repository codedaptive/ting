// codechi:test zit
mod integration {
    use shared::{EdgeKind, Provenance};

    use crate::database::test_store::{edge, file, node, seeded};
    use crate::layer_file::{EdgeOverride, HeldPath, LayerFileReads, LayerFileWrites, NodePair, OverrideCause};
    use crate::{EdgeKey, EdgeReads, FileWrites, IndexLayer, LayeredStore, StoreBatch};

    #[test]
    fn zit_retarget_own_edges_respects_visible_edges_below() {
        for (case, target, overridden, own_count) in [
            ("overridden", "new2", true, 1),
            ("free", "free", false, 1),
            ("visible", "new2", false, 0),
        ] {
            let (dir, base) = seeded(case);
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            layer.replace_file_rows(&["a.ts"], &StoreBatch {
                nodes: &[node("new2", "Beta", "a.ts", 6)],
                files: &[file("a.ts", "new")],
                ..Default::default()
            }).unwrap();
            layer.replace_held_paths(&["a.ts"], &[HeldPath {
                path: "a.ts".into(), blob_id: Some("new".into()),
            }], &[]).unwrap();
            layer.replace_node_pairs("a.ts", &[NodePair {
                layer_node_id: "new2".into(), base_node_id: "a2".into(),
            }]).unwrap();
            let below = edge("b1", "a2", EdgeKind::Calls, None);
            if overridden {
                layer.replace_edge_overrides(&[EdgeOverride {
                    hidden: EdgeKey::from(&below),
                    causes: [OverrideCause::Name("Beta".into())].into_iter().collect(),
                }]).unwrap();
            }
            let mut from = edge("b1", "old", EdgeKind::Calls, None);
            from.provenance = Some(Provenance::Scip);
            let mut to = edge("b1", target, EdgeKind::Calls, None);
            to.provenance = Some(Provenance::Scip);
            layer.write_batch(&StoreBatch { edges: &[from.clone()], ..Default::default() }).unwrap();
            assert_eq!(LayerFileWrites::retarget_own_edges(&layer, &[(
                EdgeKey::from(&from), EdgeKey::from(&to),
            )]).unwrap(), 1, "{case}");
            let visible = if case == "visible" {
                vec![edge("b1", "new2", EdgeKind::Calls, None)]
            } else if overridden {
                vec![to.clone()]
            } else {
                vec![to.clone(), edge("b1", "new2", EdgeKind::Calls, None)]
            };
            assert_eq!(layer.edges_out("b1", &[]).unwrap(), visible, "{case}");
            assert_eq!(layer.drop_own_edges(&[EdgeKey::from(&from)]).unwrap(), 0, "{case}");
            assert_eq!(layer.drop_own_edges(&[EdgeKey::from(&to)]).unwrap(), own_count, "{case}");
        }
    }

    #[test]
    fn zit_retarget_and_drop_only_the_layers_own_edges() {
        let (dir, base) = seeded("layer-own-edges");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let below = edge("b1", "a2", EdgeKind::Calls, None);
        let mut old = edge("first", "a1", EdgeKind::Calls, Some(3));
        old.metadata = Some([("name".into(), "alpha".into())].into_iter().collect());
        old.provenance = Some(Provenance::Scip);
        let mut new = edge("second", "b1", EdgeKind::References, Some(7));
        new.column = Some(4);
        new.metadata = old.metadata.clone();
        new.provenance = old.provenance;
        let held = edge("third", "a1", EdgeKind::Calls, None);
        let rows = [old.clone(), held.clone()];
        layer.write_batch(&StoreBatch { edges: &rows, ..Default::default() }).unwrap();

        for (from, to, count) in [(&below, &new, 0), (&old, &old, 0), (&old, &new, 1)] {
            let before = layer.content_revision().unwrap();
            let moves = [(EdgeKey::from(from), EdgeKey::from(to))];
            assert_eq!(layer.retarget_own_edges(&moves).unwrap(), count, "{moves:?}");
            assert_eq!(layer.content_revision().unwrap() > before, count != 0);
        }
        assert!(layer.edges_out("first", &[]).unwrap().is_empty());
        assert_eq!(layer.edges_out("second", &[]).unwrap(), [new.clone()]);
        let collision = [(EdgeKey::from(&new), EdgeKey::from(&held))];
        assert_eq!(layer.retarget_own_edges(&collision).unwrap(), 1);
        assert!(layer.edges_out("second", &[]).unwrap().is_empty());
        assert_eq!(layer.edges_out("third", &[]).unwrap(), [held.clone()]);

        let before = layer.content_revision().unwrap();
        let keys = [EdgeKey::from(&held)];
        assert_eq!(layer.drop_own_edges(&keys).unwrap(), 1);
        assert!(layer.content_revision().unwrap() > before);
        assert_eq!(layer.drop_own_edges(&keys).unwrap(), 0);
        assert_eq!(layer.edges_out("b1", &[]).unwrap(), [below]);
        assert!(layer.edge_overrides().unwrap().is_empty());
    }
}
