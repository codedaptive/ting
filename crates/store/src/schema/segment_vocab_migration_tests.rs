// codechi:test zit

use persistence_kit::SchemaOperation;

#[test]
fn zut_segment_vocab_migration_creates_declared_table_from_v4_to_v5() {
    let schema = super::store_schema();
    let table = schema.tables.iter().find(|table| table.name == "name_segment_vocab").unwrap();
    let step = schema.migrations.iter().find(|step| step.to_version == 5).unwrap();
    assert_eq!((step.from_version, step.to_version), (4, 5));
    assert_eq!(step.operations.len(), 1);
    let SchemaOperation::CreateTable(created) = &step.operations[0] else { panic!("expected CreateTable") };
    assert_eq!(format!("{created:?}"), format!("{table:?}"));
}
