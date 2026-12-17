// codechi:test zut
use super::table_meta::TableMeta;

#[test]
fn default_is_empty_tables() {
    let meta = TableMeta::default();
    assert_eq!((meta.node_count, meta.edge_count, meta.ref_count), (0, 0, 0));
    assert!(meta.errors.is_empty());
}
