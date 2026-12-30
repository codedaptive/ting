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
    fn zit_bm25_totals_read_one_state() {
        for (shadowed, before, after) in [
            (&[][..], SearchTotals { documents: 3, tokens: 12 }, SearchTotals { documents: 4, tokens: 15 }),
            (&["b.ts"][..], SearchTotals { documents: 2, tokens: 9 }, SearchTotals { documents: 3, tokens: 12 }),
        ] {
            let (_dir, store) = fixture("bm25-totals-one-state");
            let path = store.path().to_path_buf();
            crate::database::test_store::commit_after_read(&store, |table, _| table == "search_lengths", 1, move || {
                let writer = crate::Store::open_writer(&path).unwrap();
                let mut d = node("d", "delta", "d.ts", 1);
                d.qualified_name = "delta".into();
                writer.write_batch(&StoreBatch { nodes: &[d], ..Default::default() }).unwrap();
            });
            assert_eq!(store.search_totals(shadowed).unwrap(), before, "shadowed: {shadowed:?}");
            assert_eq!(store.search_totals(shadowed).unwrap(), after, "shadowed: {shadowed:?}");
        }
    }

    #[test]
    fn zit_bm25_totals_refuse_a_corrupt_length() {
        for shadowed in [&[][..], &["a.ts"][..]] {
            let (_dir, store) = fixture("bm25-totals-corrupt-length");
            let db = rusqlite::Connection::open(store.path()).unwrap();
            db.execute_batch("UPDATE search_lengths SET length = 'x' WHERE file_path = 'a.ts';").unwrap();
            match store.search_totals(shadowed) {
                Err(StoreError::Row(crate::row::RowError::WrongType { column: "length", .. })) => {}
                other => panic!("shadowed {shadowed:?}: expected a wrong-type length error: {other:?}"),
            }
        }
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
