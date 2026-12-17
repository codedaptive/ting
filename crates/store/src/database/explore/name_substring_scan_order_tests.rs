// codechi:test zit
//! Each kind shape calibrates once; a cached unsupported order retains the SQL fallback.

mod integration {
    use super::super::build_name_substring_index::build_name_substring_index;
    use super::super::name_substring_scan_order::name_substring_scan_order;
    use super::super::record_reads::record_reads;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_index_scan_order_is_calibrated_once_per_kind_shape() {
        let (_dir, store) = writer("substring-order");
        store
            .write_batch(&StoreBatch {
                nodes: &[node("a", "Item", "z.ts", 1), node("b", "Item", "a.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        let index = build_name_substring_index(&store).unwrap().unwrap();
        let reads = record_reads(&store);
        let kinds = vec!["function".to_string()];
        assert_eq!(
            name_substring_scan_order(&store, &index, &kinds).unwrap(),
            Some(true)
        );
        assert_eq!(
            name_substring_scan_order(&store, &index, &kinds).unwrap(),
            Some(true)
        );
        assert_eq!(reads.lock().unwrap().len(), 1);
        assert_eq!(reads.lock().unwrap()[0].1, ["id", "updated_at"]);
        index.orders.lock().unwrap().insert(kinds.clone(), None);
        assert_eq!(
            name_substring_scan_order(&store, &index, &kinds).unwrap(),
            None
        );
        assert_eq!(reads.lock().unwrap().len(), 1);
    }
}
