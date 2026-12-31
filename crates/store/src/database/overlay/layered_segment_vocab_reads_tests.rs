// codechi:test zit
mod integration {
    use std::collections::BTreeMap;
    use persistence_kit::TypedValue;
    use crate::database::test_store::{file, node, writer};
    use crate::{LayeredStore, SegmentVocabReads, Store, StoreBatch, StoreError};

    fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
        rows.iter().map(|(s, n)| (s.to_string(), n.to_string())).collect()
    }

    #[test]
    fn zit_segment_vocab_layered_union_deduplicates_and_pages() {
        let (dir, base) = writer("segment-union");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1), node("b", "OrderStateMachine", "b.ts", 1)],
            ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[node("c", "OrderStateMachine", "c.ts", 1), node("d", "orderId", "d.ts", 1), node("e", "zebra", "e.ts", 1)],
            ..Default::default()
        }).unwrap();
        let expected = pairs(&[
            ("alpha", "alpha"), ("id", "orderId"), ("machine", "OrderStateMachine"),
            ("order", "OrderStateMachine"), ("order", "orderId"), ("state", "OrderStateMachine"), ("zebra", "zebra"),
        ]);
        assert_eq!(layer.name_segment_vocab_after(None, 100).unwrap(), expected);
        let mut after: Option<(String, String)> = None;
        let mut found = Vec::new();
        loop {
            let page = layer.name_segment_vocab_after(after.as_ref().map(|(s, n)| (s.as_str(), n.as_str())), 1).unwrap();
            if page.is_empty() { break; }
            assert_eq!(page.len(), 1);
            assert!(after.as_ref().is_none_or(|key| page[0] > *key));
            after = Some(page[0].clone());
            found.extend(page);
        }
        assert_eq!(found, expected);
        assert!(layer.name_segment_vocab_after(None, 0).unwrap().is_empty());
    }

    #[test]
    fn zit_segment_vocab_layered_keeps_tombstoned_base_pairs() {
        let (dir, base) = writer("segment-tombstone");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)], files: &[file("a.ts", "base")], ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("a.ts".into()))])).map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        assert_eq!(layer.name_segment_vocab_after(None, 10).unwrap(), pairs(&[("alpha", "alpha")]));
    }

    #[test]
    fn zit_segment_vocab_three_deep_union() {
        let (dir, base) = writer("segment-three-deep");
        base.write_batch(&StoreBatch { nodes: &[node("a", "alpha", "a.ts", 1)], ..Default::default() }).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        middle.overlay.write_batch(&StoreBatch { nodes: &[node("b", "beta", "b.ts", 1)], ..Default::default() }).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        top.overlay.write_batch(&StoreBatch { nodes: &[node("c", "gamma", "c.ts", 1)], ..Default::default() }).unwrap();
        assert_eq!(top.name_segment_vocab_after(None, 10).unwrap(), pairs(&[("alpha", "alpha"), ("beta", "beta"), ("gamma", "gamma")]));
        assert_eq!(top.name_segment_vocab_after(Some(("alpha", "alpha")), 1).unwrap(), pairs(&[("beta", "beta")]));
    }

    #[test]
    fn zit_segment_vocab_layered_rejects_stale_pin() {
        let (dir, base) = writer("segment-stale-pin");
        let path = base.path().to_path_buf();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let writer = Store::open_writer(&path).unwrap();
        writer.write_batch(&StoreBatch { files: &[file("changed.ts", "changed")], ..Default::default() }).unwrap();
        assert!(matches!(layer.name_segment_vocab_after(None, 10), Err(StoreError::StaleLayer { .. })));
        assert!(matches!(layer.name_segment_vocab_after(None, 0), Err(StoreError::StaleLayer { .. })));
    }
}
