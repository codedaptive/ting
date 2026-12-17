// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::{SearchTotals, StoreBatch, StoreError};

    fn fixture(label: &str) -> (crate::test_dir::TestDir, crate::Store) {
        let (dir, store) = writer(label);
        store.fill_search_counts().unwrap();
        let mut a = node("a", "alpha", "a.ts", 1);
        a.qualified_name = "alpha alpine".into();
        a.docstring = Some("alpha alpha".into());
        let mut b = node("b", "beta", "b.ts", 1);
        b.qualified_name = "beta".into();
        let mut c = node("c", "alpha", "c.ts", 1);
        c.qualified_name = "alpha".into();
        store.write_batch(&StoreBatch { nodes: &[a, b, c], ..Default::default() }).unwrap();
        (dir, store)
    }

    #[test]
    fn zit_bm25_totals_exclude_shadowed_files_once() {
        let (_dir, store) = fixture("bm25-totals");
        // a: six tokens; b and c: three each. Three nodes, twelve tokens.
        assert_eq!(store.search_totals(&[]).unwrap(), SearchTotals { documents: 3, tokens: 12 });
        // Removing a leaves b and c, three tokens each.
        assert_eq!(store.search_totals(&["a.ts", "a.ts", "missing.ts"]).unwrap(), SearchTotals { documents: 2, tokens: 6 });
        // Only c remains: c, alpha, alpha.
        assert_eq!(store.search_totals(&["a.ts", "b.ts"]).unwrap(), SearchTotals { documents: 1, tokens: 3 });
    }

    #[test]
    fn zit_bm25_totals_refuse_pending_counts() {
        let (_dir, store) = fixture("bm25-totals-pending");
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        match store.search_totals(&[]) {
            Err(StoreError::Unreadable { path, reason }) => {
                assert_eq!(path, store.path());
                assert!(reason.contains("not built yet") && reason.contains("fill_search_counts"), "{reason}");
            }
            other => panic!("expected pending counts error: {other:?}"),
        }
    }
}
