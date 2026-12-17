// codechi:test zut
//! `index_layout_migration`: its versions and the indexes it drops.

use persistence_kit::SchemaOperation;

use super::index_layout_migration::index_layout_migration;

#[test]
fn zut_drops_the_composite_reference_and_unread_edges_indexes_from_v7_to_v8() {
    let migration = index_layout_migration();
    assert_eq!((migration.from_version, migration.to_version), (7, 8));
    let dropped: Vec<&str> = migration
        .operations
        .iter()
        .map(|operation| match operation {
            SchemaOperation::DropIndex { name } => name.as_str(),
            other => panic!("only DropIndex expected, found {other:?}"),
        })
        .collect();
    assert_eq!(
        dropped,
        [
            "idx_unresolved_status_id",
            "idx_unresolved_file_status_id",
            "idx_unresolved_status_tail",
            "idx_unresolved_status_kind_tail",
            "idx_unresolved_status_kind_name",
            "idx_unresolved_module_name",
            "idx_unresolved_module_member",
            "idx_edges_source_kind",
            "idx_edges_provenance",
        ]
    );
}
