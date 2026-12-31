// codechi:test rit
use persistence_kit::{ColumnType, SchemaOperation, Storage};

use super::search_kit_id::SEARCH_KIT_ID;
use super::search_schema::search_schema;
use super::search_schema_version::SEARCH_SCHEMA_VERSION;
use super::sidecar_storage::sidecar_storage;
use ::shared::test_support::TempDir;

#[test]
fn every_column_is_int_or_text_so_a_reader_needs_no_open() {
    let schema = search_schema();
    for table in &schema.tables {
        for column in &table.columns {
            assert!(
                matches!(column.column_type, ColumnType::Int | ColumnType::Text),
                "{}.{}",
                table.name,
                column.name
            );
        }
    }
}

#[test]
fn opening_records_the_version_under_the_sidecar_kit_id() {
    let dir = TempDir::new("search-schema");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    assert_eq!(
        storage.current_schema_version_for(SEARCH_KIT_ID).unwrap(),
        SEARCH_SCHEMA_VERSION
    );
}

#[test]
fn format_four_declares_search_docs_and_a_meta_row_with_the_stamp_basis() {
    let schema = search_schema();
    assert_eq!((SEARCH_SCHEMA_VERSION, schema.version), (4, 4));
    let mut names: Vec<&str> = schema.tables.iter().map(|t| t.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["search_docs", "search_meta"]);
    let columns = |table: &str| -> Vec<(String, bool)> {
        let declared = schema.tables.iter().find(|t| t.name == table).unwrap();
        declared
            .columns
            .iter()
            .map(|c| (c.name.clone(), c.nullable))
            .collect()
    };
    let required = |name: &str| (name.to_string(), false);
    assert_eq!(
        columns("search_docs"),
        [
            required("node_id"),
            required("file_path"),
            required("length"),
            required("tier")
        ]
    );
    assert_eq!(
        columns("search_meta"),
        [
            required("id"),
            required("documents"),
            required("total_tokens"),
            required("base_generation"),
            required("delta_generation"),
            ("store_revision".to_string(), true),
            ("stamp_basis".to_string(), true)
        ]
    );
}

#[test]
fn the_migrations_add_the_stamp_drop_the_terms_table_and_the_pad_count_then_add_the_basis() {
    let schema = search_schema();
    let steps: Vec<(i32, i32)> = schema
        .migrations
        .iter()
        .map(|m| (m.from_version, m.to_version))
        .collect();
    assert_eq!(steps, [(1, 2), (2, 3), (3, 4)]);
    assert!(matches!(
        schema.migrations[2].operations.as_slice(),
        [SchemaOperation::AddColumn { table, column }]
            if table == "search_meta" && column.name == "stamp_basis" && column.nullable
    ));
    assert!(matches!(
        schema.migrations[0].operations.as_slice(),
        [SchemaOperation::AddColumn { table, column }]
            if table == "search_meta" && column.name == "store_revision" && column.nullable
    ));
    let drops = &schema.migrations[1].operations;
    assert_eq!(drops.len(), 2, "{drops:?}");
    assert!(drops
        .iter()
        .any(|op| matches!(op, SchemaOperation::DropTable { name } if name == "search_terms")));
    assert!(drops.iter().any(|op| matches!(
        op,
        SchemaOperation::DropColumn { table, column_name }
            if table == "search_meta" && column_name == "delta_pads"
    )));
}
