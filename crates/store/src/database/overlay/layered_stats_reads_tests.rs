// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::StatsReads;

    #[test]
    fn zit_totals_respect_additional_shadowed_paths() {
        let f = fixture("merged-stats-totals");
        for paths in [&[][..], &["a.ts"][..], &["b.ts"][..], &["a.ts", "b.ts"][..]] {
            assert_eq!(f.layer.search_totals(paths).unwrap(), f.oracle.search_totals(paths).unwrap());
        }
    }

    #[test]
    fn zit_totals_read_one_state_during_overlay_commit() {
        use crate::database::test_store::{file, node, writer};
        use crate::{LayeredStore, SearchTotals, Store, StoreBatch, StoreError};

        for (case, commits) in [("one commit", 1), ("a commit on every read", usize::MAX)] {
            let (dir, base) = writer("layered-totals-one-state");
            base.fill_search_counts().unwrap();
            let mut a = node("a", "alpha", "a.ts", 1);
            a.qualified_name = "alpha".into();
            let mut b = node("b", "beta", "b.ts", 1);
            b.qualified_name = "beta".into();
            base.write_batch(&StoreBatch {
                nodes: &[a, b],
                files: &[file("a.ts", "a"), file("b.ts", "b")],
                ..Default::default()
            }).unwrap();
            let base_path = base.path().to_path_buf();
            let overlay_path = dir.join("overlay.db");
            let action_path = overlay_path.clone();
            crate::database::test_store::commit_after_read(&base, |table, _| table == "search_lengths", commits, move || {
                let writer = LayeredStore::open(&action_path, Box::new(Store::open_writer(&base_path).unwrap())).unwrap();
                let mut replacement = node("new", "gamma", "b.ts", 1);
                replacement.qualified_name = "gamma".into();
                writer.overlay.write_batch(&StoreBatch {
                    nodes: &[replacement],
                    files: &[file("b.ts", "new")],
                    ..Default::default()
                }).unwrap();
            });
            let layer = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
            let during = layer.search_totals(&[]);
            if commits == 1 {
                let quiet = layer.search_totals(&[]).unwrap();
                assert_eq!(quiet, SearchTotals { documents: 2, tokens: 6 }, "{case}");
                assert_eq!(during.unwrap(), quiet, "{case}");
            } else {
                assert!(matches!(during, Err(StoreError::Unsettled { tries: 3 })), "{case}: {during:?}");
            }
        }
    }

    #[test]
    fn zit_term_counts_respect_additional_shadowed_paths() {
        let f = fixture("merged-stats-terms");
        for paths in [&[][..], &["a.ts"][..], &["b.ts"][..]] {
            assert_eq!(f.layer.term_document_counts(&["match", "missing"], paths).unwrap(), f.oracle.term_document_counts(&["match", "missing"], paths).unwrap());
        }
    }

    #[test]
    fn zit_prefix_counts_respect_additional_shadowed_paths() {
        let f = fixture("merged-stats-prefixes");
        for paths in [&[][..], &["a.ts"][..], &["b.ts"][..]] {
            assert_eq!(f.layer.prefix_document_counts(&["", "mat", "missing"], paths).unwrap(), f.oracle.prefix_document_counts(&["", "mat", "missing"], paths).unwrap());
        }
    }
}
