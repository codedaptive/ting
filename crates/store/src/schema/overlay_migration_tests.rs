// codechi:test zit
//! Longer than its code: the integration case builds a version 3 file by hand, fills five tables by raw SQL and checks
//! the rows survive the upgrade.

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

mod integration {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
    use rusqlite::Connection;

    use crate::database::Store;
    use crate::schema::store_schema;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_overlay_upgrade_from_v3_preserves_rows_and_records_current_version() {
        let dir = TestDir::new("overlay-upgrade-v3");
        let path = dir.join("index.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(
            RowKey::nil(),
            BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 },
        )).unwrap();
        let mut schema = store_schema();
        schema.version = 3;
        schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|column| column.name != "row_id");
        schema.tables.retain(|table| !["path_tombstones", "edge_overrides", "reference_overrides", "name_segment_vocab"].contains(&table.name.as_str()));
        schema.migrations.retain(|migration| migration.to_version <= 3);
        kit.open(&schema).unwrap();
        drop(kit);
        let raw = Connection::open(&path).unwrap();
        raw.execute_batch("INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,updated_at) VALUES ('n','function','Alpha','alpha','alpha','a.ts','typescript',1,3,0,1,1);
            INSERT INTO edges (source,target,kind,line,col) VALUES ('n','target','calls',1,2);
            INSERT INTO unresolved_refs (from_node_id,reference_name,reference_kind,line,col,member_tail) VALUES ('n','missing','calls',3,4,'missing');
            INSERT INTO files (path,content_hash,language,size,modified_at,indexed_at) VALUES ('a.ts','hash','typescript',10,1,2);
            INSERT INTO project_metadata (key,value,updated_at) VALUES ('custom','kept',1);").unwrap();
        drop(raw);
        // The Kit creates declared tables before replaying migrations, so this proves the stamp and preserved rows, not that the step's creates ran.
        let store = Store::open_writer(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), 9);
        let raw = Connection::open(&path).unwrap();
        for name in ["path_tombstones", "edge_overrides", "reference_overrides"] {
            let exists: i64 = raw.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1", [name], |r| r.get(0)).unwrap();
            assert_eq!(exists, 1, "{name}");
        }
        for (table, column, value) in [("nodes", "name", "Alpha"), ("edges", "target", "target"), ("unresolved_refs", "reference_name", "missing"), ("files", "content_hash", "hash")] {
            let count: i64 = raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
            assert_eq!(count, 1, "{table}");
            let found: String = raw.query_row(&format!("SELECT {column} FROM {table}"), [], |r| r.get(0)).unwrap();
            assert_eq!(found, value, "{table}");
        }
        let metadata: (i64, String) = raw.query_row("SELECT count(*), max(value) FROM project_metadata WHERE key='custom'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(metadata, (1, "kept".into()));
    }
}
