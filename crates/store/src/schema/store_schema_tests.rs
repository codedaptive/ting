// codechi:test zit
//! `store_schema`: every column is Int or Text, and every index names columns its table has.
//! Longer than its code: the tests walk every declared table, column, index and migration step.

use persistence_kit::ColumnType;

use super::{store_schema, STORE_KIT_ID, STORE_SCHEMA_VERSION};

#[test]
fn overlay_metadata_key_literals() {
    assert_eq!(crate::schema::LAYER_KIND_KEY, "layer_kind");
    assert_eq!(crate::schema::LAYER_KIND_INDEX, "index");
    assert_eq!(crate::schema::LAYER_KIND_OVERLAY, "overlay");
    assert_eq!(crate::schema::BASE_CONTENT_REVISION_KEY, "base_content_revision");
    assert_eq!(crate::schema::WRITE_COUNT_KEY, "write_count");
    assert_eq!(crate::schema::INDEX_INCOMPLETE_KEY, "index_incomplete");
    assert_eq!(crate::schema::COPIED_IN_KEY, "copied_in");
    assert_eq!(crate::schema::INDEXED_AT_COMMIT_KEY, "indexed_at_commit");
}

#[test]
fn zut_segment_vocab_schema_declares_eleven_tables() {
    let schema = store_schema();
    assert_eq!(schema.kit_id, STORE_KIT_ID);
    assert_eq!(schema.version, STORE_SCHEMA_VERSION);
    let names: Vec<&str> = schema.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "nodes",
            "edges",
            "files",
            "unresolved_refs",
            "project_metadata",
            "search_lengths",
            "search_terms",
            "path_tombstones",
            "edge_overrides",
            "reference_overrides",
            "name_segment_vocab"
        ]
    );
}

#[test]
fn zut_migrations_form_a_contiguous_ladder_to_the_current_version() {
    let mut migrations = store_schema().migrations;
    migrations.sort_by_key(|step| step.from_version);
    assert_eq!(migrations.first().unwrap().from_version, 1);
    for pair in migrations.windows(2) {
        assert_eq!(pair[0].to_version, pair[1].from_version);
    }
    assert_eq!(migrations.last().unwrap().to_version, STORE_SCHEMA_VERSION);
    assert_eq!(migrations.iter().map(|step| step.to_version).collect::<Vec<_>>(), [2, 3, 4, 5, 6, 7, 8, 9, 11]);
}

#[test]
fn zut_schema_version_is_eleven() {
    assert_eq!(STORE_SCHEMA_VERSION, 11);
    assert_eq!(store_schema().version, 11);
}

#[test]
fn every_column_is_int_or_text_so_a_reader_needs_no_schema() {
    for table in store_schema().tables {
        for column in &table.columns {
            assert!(
                matches!(column.column_type, ColumnType::Int | ColumnType::Text),
                "{}.{}",
                table.name,
                column.name
            );
        }
        assert!(table.generated_columns.is_empty(), "{}", table.name);
    }
}

#[test]
fn every_index_and_key_names_columns_of_its_table() {
    let schema = store_schema();
    for index in &schema.indices {
        let table = schema
            .tables
            .iter()
            .find(|t| t.name == index.table)
            .expect("table");
        for column in &index.columns {
            assert!(
                table.columns.iter().any(|c| &c.name == column),
                "{} {column}",
                index.name
            );
        }
    }
    for table in &schema.tables {
        let keys = table
            .primary_key
            .iter()
            .chain(table.unique_constraints.iter().flatten());
        for column in keys {
            assert!(
                table.columns.iter().any(|c| &c.name == column),
                "{} {column}",
                table.name
            );
        }
    }
}

mod integration {
    #[test]
    fn zit_overlay_fresh_store_has_empty_tables() {
        let dir = crate::test_dir::TestDir::new("overlay-fresh-schema");
        let path = dir.join("index.db");
        let _store = crate::database::Store::open_writer(&path).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        for name in ["path_tombstones", "edge_overrides", "reference_overrides"] {
            let count: i64 = raw.query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1", [name], |r| r.get(0),
            ).unwrap();
            assert_eq!(count, 1, "missing {name}");
            let rows: i64 = raw.query_row(&format!("SELECT count(*) FROM {name}"), [], |r| r.get(0)).unwrap();
            assert_eq!(rows, 0, "nonempty {name}");
        }
    }
}

#[test]
fn old_files_migrate_without_inventing_declarations() {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
    let dir = crate::test_dir::TestDir::new("test-level-v9");
    let path = dir.join("index.db");
    let kit = SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite { path: path.to_str().unwrap().into(), busy_timeout_secs: 1.0 },
    )).unwrap();
    let mut schema = store_schema();
    schema.version = 9;
    schema.migrations.retain(|step| step.to_version <= 9);
    schema.indices.retain(|index| index.name != "idx_files_declared_tests");
    let files = schema.tables.iter_mut().find(|table| table.name == "files").unwrap();
    files.columns.retain(|col| col.name != "test_level");
    kit.open(&schema).unwrap();
    drop(kit);
    rusqlite::Connection::open(&path).unwrap().execute(
        "INSERT INTO files (path,content_hash,language,size,modified_at,indexed_at) VALUES ('tests/a.rs','h','rust',1,1,1)",
        [],
    ).unwrap();
    let store = crate::database::Store::open_writer(&path).unwrap();
    assert!(store.declared_test_paths().unwrap().is_empty());
    let file = store.file_by_path("tests/a.rs").unwrap().unwrap();
    assert!(file.is_test());
    assert_eq!(file.test_level, None);
}
