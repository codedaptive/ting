// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, reference, seeded};
    use crate::layer_file::{
        EdgeOverride, HeldPath, LayerFileReads, LayerFileWrites, NodePair, OverrideCause, ReferenceOverride,
    };
    use crate::{EdgeKey, EdgeReads, FileWrites, LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_retarget_moves_the_hide_to_the_new_key_and_merges_causes() {
        let (dir, base) = seeded("layer-retarget");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let old = edge("a1", "b1", EdgeKind::Calls, Some(2));
        let new = edge("a2", "b1", EdgeKind::Calls, Some(6));
        let name = OverrideCause::Name("alpha".into());
        let config = OverrideCause::ModuleConfigurationFile("tsconfig.json".into());
        let entry = EdgeOverride { hidden: EdgeKey::from(&old), causes: BTreeSet::from([name.clone()]) };
        layer.replace_edge_overrides(&[entry]).unwrap();
        assert_eq!(layer.edges_in("b1", &[]).unwrap(), [new.clone()]);
        let moves = [(EdgeKey::from(&old), EdgeKey::from(&new))];
        assert_eq!(layer.retarget_edge_overrides(&moves).unwrap(), 1);
        assert_eq!(layer.edges_in("b1", &[]).unwrap(), [old]);
        assert_eq!(layer.retarget_edge_overrides(&moves).unwrap(), 0);
        assert_eq!(layer.edge_overrides().unwrap(), [EdgeOverride {
            hidden: EdgeKey::from(&new), causes: BTreeSet::from([name.clone()]),
        }]);

        let from = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
        let to = ReferenceKey::from(&reference("a2", "store.get", "a.ts"));
        layer.replace_reference_overrides(&[
            ReferenceOverride { hidden: from.clone(), causes: BTreeSet::from([name.clone()]) },
            ReferenceOverride { hidden: to.clone(), causes: BTreeSet::from([config.clone()]) },
        ]).unwrap();
        assert_eq!(layer.retarget_reference_overrides(&[(from, to.clone())]).unwrap(), 1);
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride {
            hidden: to, causes: BTreeSet::from([name, config]),
        }]);
    }

    #[test]
    fn zit_pairs_are_replaced_per_path_and_leave_with_it() {
        let (dir, base) = seeded("layer-held-pairs");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let nodes = [node("new1", "alpha", "a.ts", 2), node("new2", "Beta", "a.ts", 6)];
        layer.replace_file_rows(&["a.ts"], &StoreBatch {
            nodes: &nodes, files: &[file("a.ts", "new")], ..Default::default()
        }).unwrap();
        let held = HeldPath { path: "a.ts".into(), blob_id: Some("new".into()) };
        layer.replace_held_paths(&["a.ts"], &[held], &[]).unwrap();
        for (layer_id, base_id) in [("new1", "a1"), ("new2", "a2")] {
            let pair = NodePair { layer_node_id: layer_id.into(), base_node_id: base_id.into() };
            assert_eq!(LayerFileWrites::replace_node_pairs(&layer, "a.ts", std::slice::from_ref(&pair)).unwrap(), 1);
            assert_eq!(layer.pairs_of_layer_nodes(&[layer_id]).unwrap(), [pair.clone()]);
            assert_eq!(layer.pairs_of_base_nodes(&["a1", "a2"]).unwrap(), [pair]);
        }
        layer.replace_held_paths(&["a.ts"], &[], &["a.ts"]).unwrap();
        assert!(layer.pairs_of_base_nodes(&["a1", "a2"]).unwrap().is_empty());
        assert!(LayerFileReads::held_paths(&layer).unwrap().is_empty());
        let unpaired = OverrideCause::UnpairedNode("a2".into());
        let hidden = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
        assert!(layer.edge_overrides().unwrap().iter().any(|entry| entry.hidden == hidden && entry.causes.contains(&unpaired)));
        layer.replace_held_paths(&["a.ts"], &[], &[]).unwrap();
        assert!(layer.edge_overrides().unwrap().is_empty());
        assert!(layer.pairs_of_layer_nodes(&["new2"]).unwrap().is_empty());
        assert!(layer.tombstones().unwrap().is_empty());
    }

    #[test]
    fn zit_a_held_source_returned_keeps_its_edge_into_a_tombstone_hidden() {
        let (dir, base) = seeded("layer-held-source-returns");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.replace_file_rows(&["b.ts"], &StoreBatch {
            nodes: &[node("b1", "alpha", "b.ts", 1)], files: &[file("b.ts", "new-b")], ..Default::default()
        }).unwrap();
        layer.replace_held_paths(&["a.ts"], &[], &["a.ts"]).unwrap();
        layer.replace_held_paths(&["b.ts"], &[], &[]).unwrap();
        assert!(layer.edges_into(&["a2"], &[]).unwrap().is_empty());
    }

    #[test]
    fn zit_last_cause_restores_the_edge_below() {
        let (dir, base) = seeded("layer-last-cause");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let below = edge("b1", "a2", EdgeKind::Calls, None);
        let first = OverrideCause::Name("Beta".into());
        let last = OverrideCause::UnpairedNode("a2".into());
        let causes = BTreeSet::from([first.clone(), last.clone()]);
        layer.replace_edge_overrides(&[EdgeOverride {
            hidden: EdgeKey::from(&below), causes: causes.clone(),
        }]).unwrap();
        layer.replace_reference_overrides(&[ReferenceOverride {
            hidden: ReferenceKey::from(&reference("a1", "store.get", "a.ts")), causes,
        }]).unwrap();
        assert_eq!(layer.drop_override_causes(&[first]).unwrap(), 0);
        assert!(layer.edges_out("b1", &[]).unwrap().is_empty());
        assert_eq!(layer.edge_overrides().unwrap()[0].causes, BTreeSet::from([last.clone()]));
        assert_eq!(layer.drop_override_causes(&[last]).unwrap(), 2);
        assert_eq!(layer.edges_out("b1", &[]).unwrap(), [below]);
        assert!(layer.reference_overrides().unwrap().is_empty());
        assert!(layer.edge_overrides().unwrap().is_empty());
    }
}
