use shared::test_support::TempDir;
use store_handle::Store;

graph_api::full_graph_contracts!(|name| {
    let dir = TempDir::new(name);
    move |n| {
        let store = Store::open_writer(&dir.join(&format!("index-{n}.db"))).unwrap();
        store.fill_search_counts().unwrap();
        store
    }
});
