use shared::test_support::TempDir;
use store_handle::Store;
use store_overlay::LayeredStore;

graph_api::full_graph_contracts!(|name| {
    let dir = TempDir::new(name);
    move |n| {
        let base = Store::open_writer(&dir.join(&format!("base-{n}.db"))).unwrap();
        base.fill_search_counts().unwrap();
        LayeredStore::create(&dir.join(&format!("top-{n}.db")), Box::new(base)).unwrap()
    }
});

#[test]
fn stale_stack() {
    let dir = TempDir::new("project-stack");
    let path = dir.join("base.db");
    let writer = Store::open_writer(&path).unwrap();
    let reader = Store::open_reader(&path).unwrap();
    let layer = LayeredStore::create(&dir.join("top.db"), Box::new(reader)).unwrap().into_store();
    let row = graph_reader::contracts::rows::t_node("new", shared_model::NodeKind::Function);
    graph_api::contract::stale_stack(&layer, || {
        writer.write_batch(&graph_data::StoreBatch { nodes: &[row], ..Default::default() }).unwrap();
    });
}
