// codechi:test zit
//! Longer than its code: the integration case builds a version 4 file by hand and opens it as a reader and as a writer.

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

mod integration {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
    use crate::database::{Store, StoreError};
    use crate::test_dir::TestDir;
    use rusqlite::Connection;

    #[test]
    fn zit_segment_vocab_v4_reader_refused_writer_migrates_without_backfill() {
        let dir = TestDir::new("segment-vocab-v4");
        let path = dir.join("index.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0,
        })).unwrap();
        let mut schema = crate::schema::store_schema();
        schema.version = 4;
        schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|column| column.name != "row_id");
        schema.tables.retain(|table| table.name != "name_segment_vocab");
        schema.migrations.retain(|step| step.to_version <= 4);
        kit.open(&schema).unwrap();
        drop(kit);
        let raw = Connection::open(&path).unwrap();
        raw.execute("INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,updated_at) VALUES ('n','function','Alpha','alpha','alpha','a.ts','typescript',1,3,0,1,1)", []).unwrap();
        drop(raw);
        assert!(matches!(Store::open_reader(&path), Err(StoreError::SchemaVersion { found: 4, expected: 11 })));
        let writer = Store::open_writer(&path).unwrap();
        assert_eq!(writer.schema_version().unwrap(), 11);
        let raw = Connection::open(&path).unwrap();
        assert_eq!(raw.query_row("SELECT count(*) FROM name_segment_vocab", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        assert_eq!(raw.query_row("SELECT count(*) FROM nodes WHERE name='Alpha'", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        drop(raw);
        drop(writer);
        assert!(Store::open_reader(&path).is_ok());
    }
}
