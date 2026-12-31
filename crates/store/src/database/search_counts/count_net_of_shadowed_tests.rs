// codechi:test zit
mod integration {
    use persistence_kit::StoragePredicate;

    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{node, writer};
    use crate::StoreBatch;

    use super::super::count_net_of_shadowed::count_net_of_shadowed;

    #[test]
    fn zit_counts_matching_rows_outside_the_shadowed_files() {
        let (_dir, store) = writer("net-of-shadowed");
        store.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "alpha", "b.ts", 1), node("c", "gamma", "c.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let rows = store.rows();
        let alpha = text_eq("search_terms", "term", "alpha");
        assert_eq!(count_net_of_shadowed(rows.as_ref(), "search_terms", &alpha, &[]).unwrap(), 2);
        assert_eq!(count_net_of_shadowed(rows.as_ref(), "search_terms", &alpha, &["a.ts", "a.ts", "c.ts", "none.ts"]).unwrap(), 1);
        assert_eq!(count_net_of_shadowed(rows.as_ref(), "search_lengths", &StoragePredicate::IsTrue, &["b.ts"]).unwrap(), 2);
    }
}
