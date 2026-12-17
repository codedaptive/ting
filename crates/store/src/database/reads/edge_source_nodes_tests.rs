// codechi:test zit
//! `edge_source_nodes`: stored sources with their file and language; a missing source has no entry; unknown
//! language text is an error.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::Language;
    use crate::database::reads::edge_source_nodes::edge_source_nodes;
    use crate::database::test_store::edge;
    use crate::database::test_store::seeded;
    use crate::database::StoreError;

    #[test]
    fn zit_reads_the_file_and_language_of_stored_sources_only() {
        let (_dir, store) = seeded("edge-sources");
        let edges = [
            (1, edge("a1", "b1", EdgeKind::Calls, None)),
            (2, edge("gone", "b1", EdgeKind::Calls, None)),
        ];
        let rows = store.rows();
        let sources = edge_source_nodes(rows.as_ref(), &edges).expect("read");
        assert_eq!(sources.len(), 1);
        assert_eq!(sources["a1"], ("a.ts".to_string(), Language::Typescript));
    }

    #[test]
    fn zit_unknown_language_text_is_an_error() {
        let (dir, store) = seeded("edge-sources-unknown");
        let raw =
            rusqlite::Connection::open(dir.join(".ccting/ccting.db")).expect("a raw connection");
        raw.execute("UPDATE nodes SET language = 'klingon' WHERE id = 'a1'", [])
            .expect("corrupt the language");
        let edges = [(1, edge("a1", "b1", EdgeKind::Calls, None))];
        let rows = store.rows();
        let err = edge_source_nodes(rows.as_ref(), &edges).expect_err("unknown language");
        assert!(matches!(err, StoreError::Row(_)), "{err:?}");
    }
}
