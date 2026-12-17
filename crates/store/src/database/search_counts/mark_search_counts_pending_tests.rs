// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use super::super::clear_search_counts_pending::clear_search_counts_pending;
    use super::super::mark_search_counts_pending::mark_search_counts_pending;

    #[test]
    fn zit_mark_pending_sets_the_flag_without_advancing_revision() {
        let (_dir, store) = writer("mark-counts-pending");
        clear_search_counts_pending(store.rows().as_ref()).unwrap();
        let revision = store.revision().unwrap();
        mark_search_counts_pending(store.rows().as_ref()).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        assert_eq!(store.revision().unwrap(), revision);
    }

    #[test]
    fn zit_mark_pending_twice_leaves_one_flag() {
        let (_dir, store) = writer("mark-counts-twice");
        mark_search_counts_pending(store.rows().as_ref()).unwrap();
        mark_search_counts_pending(store.rows().as_ref()).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        let db = rusqlite::Connection::open(store.path()).unwrap();
        let flags: i64 = db.query_row("SELECT count(*) FROM project_metadata WHERE key = 'search_counts_pending'", [], |r| r.get(0)).unwrap();
        assert_eq!(flags, 1);
    }
}
