use graph_api::{contract, StatsReads};
use graph_data::GraphError;
use shared::test_support::TempDir;
use store_handle::Store;

#[test]
fn read_only_and_unbuilt_counts() {
    let dir = TempDir::new("graph-errors");
    let path = dir.join("base.db");
    let writer = Store::open_writer(&path).unwrap();
    assert!(matches!(StatsReads::search_totals(&writer, &[]), Err(GraphError::Unreadable(_))));
    contract::reject_writes(&Store::open_reader(&path).unwrap());
}
