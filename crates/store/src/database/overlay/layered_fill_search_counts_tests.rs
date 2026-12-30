// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{FileWrites, LayeredStore, SearchTotals, StatsReads, StoreBatch, StoreError};

    #[test]
    fn zit_fill_search_counts_builds_top_layer() {
        for case in ["layered", "into_store"] {
            let (dir, base) = writer(case);
            base.fill_search_counts().unwrap();
            base.write_batch(&StoreBatch {
                nodes: &[node("base", "root", "base.ts", 1)],
                files: &[file("base.ts", "base")],
                ..Default::default()
            }).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            layer.overlay.set_metadata("search_counts_pending", "1", 0).unwrap();
            FileWrites::write_batch(&layer, &StoreBatch {
                nodes: &[node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)],
                files: &[file("x.ts", "x"), file("y.ts", "y")],
                ..Default::default()
            }).unwrap();
            assert!(matches!(layer.overlay.search_totals(&[]), Err(StoreError::Unreadable { .. })), "{case}");
            if case == "layered" {
                assert!(layer.fill_search_counts().is_ok(), "{case}");
            }
            let handle = layer.into_store();
            if case == "into_store" {
                assert!(handle.fill_search_counts().is_ok(), "{case}");
            }
            let layer = handle.layer.as_ref().unwrap();
            assert_eq!(layer.overlay.search_totals(&[]).unwrap(), SearchTotals { documents: 2, tokens: 10 }, "{case}");
            assert_eq!(layer.overlay.metadata("search_counts_pending").unwrap(), None, "{case}");
            assert_eq!(StatsReads::search_totals(layer.as_ref(), &[]).unwrap(), SearchTotals { documents: 3, tokens: 15 }, "{case}");
        }
    }
}
