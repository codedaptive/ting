// codechi:test zit
mod integration {
    use std::collections::BTreeMap;
    use crate::database::test_store::{node, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn zit_bm25_prefix_df_counts_each_matching_node_once() {
        let (_dir, store) = writer("bm25-prefix-df");
        store.fill_search_counts().unwrap();
        let mut a = node("a", "alpha", "a.ts", 1);
        a.qualified_name = "alpha alpine".into();
        let mut b = node("b", "alpha", "b.ts", 1);
        b.qualified_name = "beta".into();
        store.write_batch(&StoreBatch { nodes: &[a, b], ..Default::default() }).unwrap();
        // a has alpha and alpine, but contributes only one to prefix al; both nodes have tokens.
        assert_eq!(store.prefix_document_counts(&["al", "al", "", "z", "AL"], &[]).unwrap(), BTreeMap::from([("".into(), 2), ("AL".into(), 0), ("al".into(), 2), ("z".into(), 0)]));
        // The a.ts node is excluded once even when the path appears twice.
        assert_eq!(store.prefix_document_counts(&["al", "alpi", ""], &["a.ts", "a.ts", "missing.ts"]).unwrap(), BTreeMap::from([("".into(), 1), ("al".into(), 1), ("alpi".into(), 0)]));
        assert_eq!(store.prefix_document_counts(&[""], &["a.ts", "b.ts"]).unwrap(), BTreeMap::from([("".into(), 0)]));
    }

    #[test]
    fn zit_bm25_prefix_df_refuses_pending_counts() {
        let (_dir, store) = writer("bm25-prefix-pending");
        store.fill_search_counts().unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        match store.prefix_document_counts(&["x"], &[]) {
            Err(StoreError::Unreadable { path, reason }) => {
                assert_eq!(path, store.path());
                assert!(reason.contains("not built yet") && reason.contains("fill_search_counts"), "{reason}");
            }
            other => panic!("expected pending counts error: {other:?}"),
        }
    }
}
