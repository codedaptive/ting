// codechi:test rit
//! Longer than its code: the override case reads the overlay's `edge_overrides` row back column by column, and the
//! watermark case writes a base and then the overlay.

mod integration {
    use std::collections::BTreeSet;

    use persistence_kit::TypedValue;
    use shared::EdgeKind;
    use crate::database::test_store::{edge, writer};
    use crate::layer_file::OverrideCause;
    use crate::{EdgeKey, EdgeWrites, FileWrites, HideCauses, IndexLayer, LayeredStore, StoreBatch};

    #[test]
    fn zit_deleting_base_edge_records_one_override_and_counts_only_visible_rows() {
        let (dir, base) = writer("write-edge-override");
        let value = edge("a", "b", EdgeKind::Calls, Some(7));
        base.write_batch(&StoreBatch { edges: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let key = EdgeKey::from(&value);
        let causes = HideCauses::from([(key.clone(), BTreeSet::from([OverrideCause::Name("b".into())]))]);
        let before = layer.content_revision().unwrap();
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[key.clone()], &causes).unwrap(), 1);
        let changed = layer.content_revision().unwrap();
        assert!(changed > before);
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[key], &causes).unwrap(), 0);
        assert_eq!(layer.content_revision().unwrap(), changed);
        let missing = EdgeKey::from(&edge("none", "b", EdgeKind::Calls, Some(7)));
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[missing], &HideCauses::new()).unwrap(), 0);
        let rows = layer.overlay.rows().query_projected("edge_overrides", &["source", "target", "kind", "line", "col"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("source"), Some(&TypedValue::Text("a".into())));
        assert_eq!(rows[0].get("target"), Some(&TypedValue::Text("b".into())));
        assert_eq!(rows[0].get("kind"), Some(&TypedValue::Text("calls".into())));
        assert_eq!(rows[0].get("line"), Some(&TypedValue::Int(7)));
        assert_eq!(rows[0].get("col"), Some(&TypedValue::Int(-1)));
    }

    /// The watermark is `(depth << 40) | the overlay's highest edge row`: `1 << 40` over a base with edges and an
    /// empty overlay, above every base id, then the overlay's second edge row once it holds two edges.
    #[test]
    fn zit_edge_watermark_is_the_overlays_highest_edge_as_a_layered_id() {
        let (dir, base) = writer("write-edge-watermark");
        let base_edges = [edge("a", "b", EdgeKind::Calls, Some(1)), edge("b", "a", EdgeKind::Calls, Some(2))];
        base.write_batch(&StoreBatch { edges: &base_edges, ..Default::default() }).unwrap();
        assert_eq!(base.max_edge_id().unwrap(), 2);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(EdgeWrites::max_edge_id(&layer).unwrap(), 1_099_511_627_776);
        let own = [edge("c", "a", EdgeKind::Calls, Some(3)), edge("c", "b", EdgeKind::Calls, Some(4))];
        FileWrites::write_batch(&layer, &StoreBatch { edges: &own, ..Default::default() }).unwrap();
        assert_eq!(EdgeWrites::max_edge_id(&layer).unwrap(), 1_099_511_627_778);
    }
}
