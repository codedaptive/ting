// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use super::super::delete_merged_edges::delete_merged_edges;
    use crate::database::test_store::{edge, writer};
    use crate::layer_file::{EdgeOverride, LayerFileReads, OverrideCause};
    use crate::{EdgeKey, HideCauses, LayeredStore, StoreBatch};

    fn named(text: &str) -> BTreeSet<OverrideCause> {
        BTreeSet::from([OverrideCause::Name(text.into())])
    }

    #[test]
    fn zit_deleting_a_shown_key_removes_its_local_copy_and_overrides_the_key_below() {
        let f = super::super::overlay_fixture_tests::fixture("delete-paired");
        let pair = crate::NodePair { base_node_id: "old-a".into(), layer_node_id: "new-a".into() };
        let shown = edge("b1", "new-a", EdgeKind::Calls, Some(1));
        f.layer.overlay.write_batch(&StoreBatch { edges: &[shown.clone()], ..Default::default() }).unwrap();
        f.layer.replace_node_pairs("a.ts", &[pair]).unwrap();
        assert_eq!(crate::CountReads::counts(&f.layer).unwrap().edges, 3);
        let key = EdgeKey::from(&shown);
        let causes = HideCauses::from([(key.clone(), named("shown"))]);
        assert_eq!(crate::EdgeWrites::delete_edges_by_key(&f.layer, &[key], &causes).unwrap(), 1);
        assert_eq!(crate::CountReads::counts(&f.layer).unwrap().edges, 2);
        assert!(f.layer.overlay.edges_out("b1", &[]).unwrap().is_empty());
        let below = EdgeKey::from(&edge("b1", "old-a", EdgeKind::Calls, Some(1)));
        assert!(f.layer.shadowed_reads().unwrap().edge_overrides.contains(&below));
        let recorded = LayerFileReads::edge_overrides(&f.layer).unwrap();
        assert!(recorded.contains(&EdgeOverride { hidden: below, causes: named("shown") }));
    }

    fn overrides(layer: &LayeredStore) -> usize {
        layer.overlay.rows().query_projected("edge_overrides", &["source"], None, &[], None, None).unwrap().len()
    }

    #[test]
    fn zit_a_key_both_layers_hold_counts_once_and_a_repeat_or_unknown_key_counts_nothing() {
        let (dir, base) = writer("delete-merged-edges");
        let shared_edge = edge("a", "b", EdgeKind::Calls, Some(1));
        let own_edge = edge("a", "c", EdgeKind::Calls, Some(2));
        base.write_batch(&StoreBatch { edges: &[shared_edge.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch { edges: &[shared_edge.clone(), own_edge.clone()], ..Default::default() }).unwrap();
        let shadow = layer.write_shadow().unwrap();
        let unknown = EdgeKey::from(&edge("x", "b", EdgeKind::Calls, Some(1)));
        let keys = [EdgeKey::from(&shared_edge), EdgeKey::from(&shared_edge), EdgeKey::from(&own_edge), unknown];
        let causes = HideCauses::from([(EdgeKey::from(&shared_edge), named("shared"))]);
        let removed = layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, &causes));
        assert_eq!(removed.unwrap(), 2);
        assert!(layer.overlay.edges_out("a", &[]).unwrap().is_empty());
        assert_eq!(overrides(&layer), 1);
    }

    #[test]
    fn zit_a_base_edge_already_hidden_is_not_overridden_again() {
        let (dir, base) = writer("delete-merged-hidden");
        let value = edge("a", "b", EdgeKind::Calls, Some(1));
        base.write_batch(&StoreBatch { edges: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let keys = [EdgeKey::from(&value)];
        let causes = HideCauses::from([(keys[0].clone(), named("value"))]);
        let shadow = layer.write_shadow().unwrap();
        assert_eq!(layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, &causes)).unwrap(), 1);
        let shadow = layer.write_shadow().unwrap();
        assert_eq!(layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, &causes)).unwrap(), 0);
        assert_eq!(overrides(&layer), 1);
    }
}
