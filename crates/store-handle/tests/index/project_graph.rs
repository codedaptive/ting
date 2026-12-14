use graph_api::contract;
use store_handle::Store;
use crate::temp_dir::TempDir;

#[test]
fn index_status() {
    let dir = TempDir::new("index_status");
    contract::index_status(&Store::open_writer(&dir.index()).unwrap());
}

#[test]
fn paired_reads() {
    let dir = TempDir::new("paired_reads");
    contract::paired_reads(&Store::open_writer(&dir.index()).unwrap());
}

#[test]
fn snapshots() {
    let dir = TempDir::new("snapshots");
    contract::snapshots(&Store::open_writer(&dir.index()).unwrap());
}
