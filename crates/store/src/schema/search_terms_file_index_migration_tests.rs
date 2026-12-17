// codechi:test zit
//! Longer than its code: it checks the step on its own and again as the schema's version 6 step.

use persistence_kit::SchemaOperation;

use super::search_terms_file_index_migration::search_terms_file_index_migration;

#[test]
fn zut_search_terms_file_index_migration_drops_only_file_index_from_v5_to_v6() {
    let migration = search_terms_file_index_migration();
    assert_eq!((migration.from_version, migration.to_version), (5, 6));
    let [SchemaOperation::DropIndex { name }] = migration.operations.as_slice() else {
        panic!("expected exactly one DropIndex operation");
    };
    assert_eq!(name, "idx_search_terms_file");
    assert_eq!(super::STORE_SCHEMA_VERSION, 11);
    let schema = super::store_schema();
    let step = schema.migrations.iter().find(|step| step.to_version == 6).unwrap();
    assert_eq!((step.from_version, step.to_version), (5, 6));
    let [SchemaOperation::DropIndex { name }] = step.operations.as_slice() else {
        panic!("expected the version 6 migration to drop exactly one index");
    };
    assert_eq!(name, "idx_search_terms_file");
}
