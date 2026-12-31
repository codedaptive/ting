// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::{IndexRead, SearchTotals, StoreBatch};

    #[test]
    fn zit_bm25_index_read_exposes_statistics_as_a_trait_object() {
        let (_dir, store) = writer("bm25-index-object");
        store.fill_search_counts().unwrap();
        let mut a = node("a", "alpha", "a.ts", 1);
        a.qualified_name = "alpha".into();
        store.write_batch(&StoreBatch { nodes: &[a], ..Default::default() }).unwrap();
        let layer: &dyn IndexRead = &store;
        // a, alpha, alpha: one document and three tokens.
        assert_eq!(layer.search_totals(&[]).unwrap(), SearchTotals { documents: 1, tokens: 3 });
        assert_eq!(layer.term_document_counts(&["alpha"], &[]).unwrap()["alpha"], 1);
        assert_eq!(layer.prefix_document_counts(&["al"], &[]).unwrap()["al"], 1);
    }

    #[test]
    fn zit_bm25_layer_counts_combine_net_of_shadowed_files() {
        let (_upper_dir, upper) = writer("bm25-upper");
        let (_lower_dir, lower) = writer("bm25-lower");
        upper.fill_search_counts().unwrap();
        lower.fill_search_counts().unwrap();
        let mut a = node("a", "alpha", "a.ts", 1);
        a.qualified_name = "alpha alpine".into();
        let mut stale = node("old", "beta", "a.ts", 1);
        stale.qualified_name = "beta".into();
        let mut b = node("b", "alpha", "b.ts", 1);
        b.qualified_name = "beta".into();
        upper.write_batch(&StoreBatch { nodes: &[a], ..Default::default() }).unwrap();
        lower.write_batch(&StoreBatch { nodes: &[stale, b], ..Default::default() }).unwrap();
        let u = upper.search_totals(&[]).unwrap();
        let l = lower.search_totals(&["a.ts"]).unwrap();
        // Live a has four tokens; live b has three: two documents, seven tokens.
        assert_eq!((u.documents + l.documents, u.tokens + l.tokens), (2, 7));
        // alpha occurs in each live node, and prefix al occurs in both nodes.
        assert_eq!(upper.term_document_counts(&["alpha"], &[]).unwrap()["alpha"] + lower.term_document_counts(&["alpha"], &["a.ts"]).unwrap()["alpha"], 2);
        assert_eq!(upper.prefix_document_counts(&["al"], &[]).unwrap()["al"] + lower.prefix_document_counts(&["al"], &["a.ts"]).unwrap()["al"], 2);
    }
}
