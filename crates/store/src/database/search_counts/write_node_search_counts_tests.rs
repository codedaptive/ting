// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};

    use super::super::write_node_search_counts::write_node_search_counts;

    #[test]
    fn zit_writes_the_length_with_repeats_and_each_distinct_term_once() {
        let (_dir, store) = writer("write-node-counts");
        let mut item = node("n", "Beta", "dir/b.ts", 1);
        item.qualified_name = "beta".into();
        item.signature = Some("beta(Gamma)".into());
        write_node_search_counts(store.rows().as_ref(), &item).unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let row: (String, i64) = raw.query_row("SELECT file_path, length FROM search_lengths WHERE node_id='n'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        // n, beta, beta, beta, gamma: five tokens.
        assert_eq!(row, ("dir/b.ts".into(), 5));
        let mut query = raw.prepare("SELECT term, file_path FROM search_terms WHERE node_id='n' ORDER BY term").unwrap();
        let terms = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(terms, [("beta".into(), "dir/b.ts".into()), ("gamma".into(), "dir/b.ts".into()), ("n".into(), "dir/b.ts".into())]);
    }
}
