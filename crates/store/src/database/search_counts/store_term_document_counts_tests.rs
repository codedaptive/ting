// codechi:test zit
mod integration {
    use std::collections::BTreeMap;
    use crate::database::test_store::{node, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn zit_bm25_exact_df_deduplicates_nodes_terms_and_shadow_paths() {
        let (_dir, store) = writer("bm25-exact-df");
        store.fill_search_counts().unwrap();
        let mut a = node("a", "alpha", "a.ts", 1);
        a.qualified_name = "alpha alpine".into();
        a.docstring = Some("alpha alpha".into());
        let mut b = node("b", "alpha", "b.ts", 1);
        b.qualified_name = "beta".into();
        store.write_batch(&StoreBatch { nodes: &[a, b], ..Default::default() }).unwrap();
        // alpha appears four times in a and once in b, so df is two, not five.
        assert_eq!(store.term_document_counts(&["alpha", "alpha", "alpine", "absent"], &[]).unwrap(), BTreeMap::from([("absent".into(), 0), ("alpha".into(), 2), ("alpine".into(), 1)]));
        // Only b remains; duplicate and absent shadow paths have no extra effect.
        assert_eq!(store.term_document_counts(&["alpha", "alpine"], &["a.ts", "a.ts", "missing.ts"]).unwrap(), BTreeMap::from([("alpha".into(), 1), ("alpine".into(), 0)]));
        assert_eq!(store.term_document_counts(&["alpha"], &["a.ts", "b.ts"]).unwrap(), BTreeMap::from([("alpha".into(), 0)]));
    }

    #[test]
    fn zit_bm25_exact_df_refuses_pending_counts() {
        let (_dir, store) = writer("bm25-term-pending");
        store.fill_search_counts().unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        match store.term_document_counts(&["x"], &[]) {
            Err(StoreError::Unreadable { path, reason }) => {
                assert_eq!(path, store.path());
                assert!(reason.contains("not built yet") && reason.contains("fill_search_counts"), "{reason}");
            }
            other => panic!("expected pending counts error: {other:?}"),
        }
    }
}
