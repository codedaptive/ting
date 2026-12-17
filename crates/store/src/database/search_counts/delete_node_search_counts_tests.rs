// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::StoreBatch;

    use super::super::delete_node_search_counts::delete_node_search_counts;

    #[test]
    fn zit_removes_only_that_nodes_rows() {
        let (_dir, store) = writer("delete-node-counts");
        store.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "x.ts", 1), node("b", "alpha", "x.ts", 5)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        delete_node_search_counts(store.rows().as_ref(), "a").unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let count = |sql: &str| raw.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(count("SELECT count(*) FROM search_lengths WHERE node_id='a'"), 0);
        assert_eq!(count("SELECT count(*) FROM search_terms WHERE node_id='a'"), 0);
        // b keeps its length row and its four distinct terms: b, alpha, x, ts.
        assert_eq!(count("SELECT count(*) FROM search_lengths WHERE node_id='b'"), 1);
        assert_eq!(count("SELECT count(*) FROM search_terms WHERE node_id='b'"), 4);
    }

    #[test]
    fn zit_a_node_without_rows_deletes_nothing() {
        let (_dir, store) = writer("delete-node-counts-none");
        assert!(delete_node_search_counts(store.rows().as_ref(), "missing").is_ok());
    }
}
