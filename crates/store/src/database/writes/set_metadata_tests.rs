// codechi:test zit
//! `Store::set_metadata`: set and replace.

mod integration {
    use crate::database::test_store::writer;

    #[test]
    fn zit_a_second_set_replaces_the_first() {
        let (_dir, store) = writer("set-metadata");
        store.set_metadata("k", "one", 1).expect("set");
        store.set_metadata("k", "two", 2).expect("set");
        assert_eq!(store.metadata("k").expect("read"), Some("two".into()));
        let raw = rusqlite::Connection::open(store.path()).expect("raw");
        let stamps: (i64, i64) = raw
            .query_row("SELECT count(*), max(updated_at) FROM project_metadata WHERE key='k'", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("stamp");
        assert_eq!(stamps, (1, 2));
    }
}
