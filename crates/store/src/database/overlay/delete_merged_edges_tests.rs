// codechi:test rit
pub(super) mod integration {
    use shared::EdgeKind;

    use super::super::delete_merged_edges::delete_merged_edges;
    use crate::database::test_store::{edge, writer};
    use crate::{EdgeKey, LayeredStore, StoreBatch};

    pub(in super::super) fn overrides(layer: &LayeredStore) -> usize {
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
        let removed = layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, None));
        let removed = removed.unwrap();
        assert!(!removed.stopped);
        assert_eq!(removed.value, 2);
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
        let shadow = layer.write_shadow().unwrap();
        let first = layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, None)).unwrap();
        assert_eq!((first.value, first.stopped), (1, false));
        let shadow = layer.write_shadow().unwrap();
        let second = layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, None)).unwrap();
        assert_eq!((second.value, second.stopped), (0, false));
        assert_eq!(overrides(&layer), 1);
    }
}
