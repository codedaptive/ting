// codechi:test zit

use persistence_kit::SchemaOperation;

use crate::schema::{overlay_migration::overlay_migration, store_schema};

#[test]
fn zut_overlay_migration_steps_from_three_to_four_and_creates_three_tables() {
    let migration = overlay_migration();
    assert_eq!((migration.from_version, migration.to_version), (3, 4));
    let mut names: Vec<&str> = migration.operations.iter().map(|operation| match operation {
        SchemaOperation::CreateTable(table) => table.name.as_str(),
        _ => panic!("expected only CreateTable operations"),
    }).collect();
    names.sort_unstable();
    assert_eq!(names, ["edge_overrides", "path_tombstones", "reference_overrides"]);
    let schema = store_schema();
    let step = schema.migrations.iter().find(|step| step.to_version == 4).unwrap();
    assert_eq!((step.from_version, step.to_version), (3, 4));
    assert_eq!(format!("{:?}", step.operations), format!("{:?}", migration.operations));
    for operation in &migration.operations {
        let SchemaOperation::CreateTable(table) = operation else { panic!("expected CreateTable") };
        let declared = schema.tables.iter().find(|candidate| candidate.name == table.name).unwrap();
        assert_eq!(format!("{table:?}"), format!("{declared:?}"));
    }
}
