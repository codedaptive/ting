use shared::test_support::TempDir;
use std::cell::Cell;
use store::{LayeredStore, Store};

macro_rules! contracts {
    ($($name:ident),*) => {$(
        #[test]
        fn $name() {
            let dir = TempDir::new(stringify!($name));
            let next = Cell::new(0);
            let path = || {
                next.set(next.get() + 1);
                dir.join(&format!("index-{}.db", next.get()))
            };
            let open = || {
                let store = Store::open_writer(&path()).unwrap();
                store.fill_search_counts().unwrap();
                store
            };
            graph_api::contract::$name(open);
            graph_api::contract::$name(|| LayeredStore::create(&path(), Box::new(open())).unwrap());
        }
    )*};
}
contracts!(node_reads, edge_reads, file_reads, count_reads, catalog_reads, file_writes, edge_writes);
contracts!(
    index_layer,
    layer_depth,
    layer_stamps,
    layered_row_ids,
    failed_parse_count_at,
    reference_reads,
    reference_writes,
    failed_references_base,
    sync_reads,
    metadata_writes,
    synthesis_writes,
    segment_vocab_reads,
    stats_reads,
    top_level_signature_nodes,
    top_level_signature_reads,
    overlay_base
);
contracts!(index_read);
