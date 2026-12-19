// codechi:test zit
use crate::database::test_store::writer;
use crate::Store;

#[test]
fn only_writers_with_pending_counts_qualify() {
    let (_dir, store) = writer("cold-support");
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    let reader = Store::open_reader(store.path()).unwrap();
    for (handle, expected) in [(&store, true), (&reader, false)] {
        assert_eq!(handle.supports_cold_resolved_write().unwrap(), expected);
    }
    store.fill_search_counts().unwrap();
    assert!(!store.supports_cold_resolved_write().unwrap());
}
