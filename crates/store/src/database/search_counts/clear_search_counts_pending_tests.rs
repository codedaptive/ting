// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use super::super::clear_search_counts_pending::clear_search_counts_pending;

    #[test]
    fn zit_clear_pending_deletes_flag_without_advancing_revision() {
        let (_dir, store) = writer("clear-counts-pending");
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        let revision = store.revision().unwrap();
        clear_search_counts_pending(store.rows().as_ref()).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
        assert_eq!(store.revision().unwrap(), revision);
    }

    #[test]
    fn zit_clear_pending_is_a_noop_when_absent() {
        let (_dir, store) = writer("clear-counts-absent");
        let db = rusqlite::Connection::open(store.path()).unwrap();
        db.execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
        store.set_metadata("unrelated", "kept", 0).unwrap();
        let revision = store.revision().unwrap();
        clear_search_counts_pending(store.rows().as_ref()).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
        assert_eq!(store.metadata("unrelated").unwrap().as_deref(), Some("kept"));
        assert_eq!(store.revision().unwrap(), revision);
    }
}
