// codechi:test rit
//! `reference_copy_ordinal_migration`: its versions and operations; a version 8 index or overlay upgraded to 9.

use persistence_kit::{ColumnType, SchemaOperation};

use super::reference_copy_ordinal_migration::reference_copy_ordinal_migration;

#[test]
fn zut_adds_the_nullable_copy_ordinal_then_runs_the_overlay_clear_from_version_eight_to_nine() {
    let migration = reference_copy_ordinal_migration();
    assert_eq!((migration.from_version, migration.to_version), (8, 9));
    let [SchemaOperation::AddColumn { table, column }, SchemaOperation::Custom { sqlite, postgresql }] =
        migration.operations.as_slice()
    else {
        panic!("AddColumn, Custom expected, found {:?}", migration.operations);
    };
    assert_eq!(table, "unresolved_refs");
    assert_eq!((column.name.as_str(), column.column_type, column.nullable), ("copy_ordinal", ColumnType::Int, true));
    assert!(sqlite.is_some());
    assert_eq!(postgresql.as_deref(), None);
}

mod integration {
    use std::path::Path;

    use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
    use rusqlite::Connection;
    use shared::{EdgeKind, ReferenceKind};

    use crate::database::Store;
    use crate::test_dir::TestDir;
    use crate::{LayeredStore, ReferenceReads, StoreError};

    const REFERENCE: &str = "INSERT INTO unresolved_refs (from_node_id,reference_name,reference_kind,line,col,member_tail) VALUES ('a','x','calls',1,2,'x')";
    const OVERRIDE: &str = "INSERT INTO reference_overrides (from_node_id,reference_name,reference_kind,line,col) VALUES ('a','x','calls',1,2)";

    /// A version 8 file at `path`, as the version 8 schema made it, then `statements` run on it.
    fn version_eight(path: &Path, statements: &[String]) {
        let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0,
        })).unwrap();
        let mut schema = crate::schema::store_schema();
        schema.version = 8;
        schema.tables.iter_mut().find(|table| table.name == "unresolved_refs").unwrap().columns.retain(|column| column.name != "copy_ordinal");
        schema.migrations.retain(|step| step.to_version <= 8);
        kit.open(&schema).unwrap();
        drop(kit);
        let raw = Connection::open(path).unwrap();
        for statement in statements {
            raw.execute(statement, []).unwrap();
        }
    }

    fn count(path: &Path, sql: &str) -> i64 {
        Connection::open(path).unwrap().query_row(sql, [], |row| row.get(0)).unwrap()
    }

    /// A version 8 overlay over a fresh base, pinned to the base's revision, holding one reference and, when
    /// `overridden`, an override of its key (the state a version 8 copy leaves).
    fn overlay(label: &str, overridden: bool) -> (TestDir, Store, std::path::PathBuf) {
        let dir = TestDir::new(label);
        let base = Store::open_writer(&dir.join("base.db")).unwrap();
        let path = dir.join("overlay.db");
        let pin = base.content_revision().unwrap();
        let mut statements = vec![
            "INSERT INTO project_metadata (key,value,updated_at) VALUES ('layer_kind','overlay',0)".to_string(),
            format!("INSERT INTO project_metadata (key,value,updated_at) VALUES ('base_content_revision','{pin}',0)"),
            REFERENCE.to_string(),
        ];
        if overridden {
            statements.push(OVERRIDE.to_string());
        }
        version_eight(&path, &statements);
        (dir, base, path)
    }

    #[test]
    fn zit_a_version_eight_overlay_with_an_override_is_cleared_unpinned_and_stale() {
        let (_dir, base, path) = overlay("copy-ordinal-v8-overlay-copies", true);
        let layer = LayeredStore::open(&path, Box::new(base)).unwrap();
        assert_eq!(count(&path, "SELECT count(*) FROM unresolved_refs WHERE copy_ordinal IS NULL"), 0);
        assert_eq!(count(&path, "SELECT count(*) FROM reference_overrides"), 0);
        assert_eq!(count(&path, "SELECT count(*) FROM project_metadata WHERE key='base_content_revision'"), 0);
        assert_eq!(count(&path, "SELECT count(*) FROM project_metadata WHERE key='layer_kind' AND value='overlay'"), 1);
        let read = ReferenceReads::references_from(&layer, "a", &[ReferenceKind::Edge(EdgeKind::Calls)]);
        assert!(matches!(read, Err(StoreError::StaleLayer { .. })), "{read:?}");
    }

    #[test]
    fn zit_a_version_eight_overlay_without_an_override_keeps_its_rows_and_pin() {
        let (_dir, base, path) = overlay("copy-ordinal-v8-overlay-plain", false);
        let layer = LayeredStore::open(&path, Box::new(base)).unwrap();
        assert_eq!(count(&path, "SELECT count(*) FROM unresolved_refs WHERE copy_ordinal IS NULL"), 1);
        assert_eq!(count(&path, "SELECT count(*) FROM project_metadata WHERE key='base_content_revision'"), 1);
        let read = ReferenceReads::references_from(&layer, "a", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        assert_eq!(read.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["x"]);
    }

    #[test]
    fn zit_a_version_eight_index_keeps_its_rows_with_a_null_copy_ordinal() {
        let dir = TestDir::new("copy-ordinal-v8-index");
        let path = dir.join("index.db");
        version_eight(&path, &[REFERENCE.to_string(), OVERRIDE.to_string()]);
        let writer = Store::open_writer(&path).unwrap();
        assert_eq!(writer.schema_version().unwrap(), 11);
        assert_eq!(count(&path, "SELECT count(*) FROM unresolved_refs WHERE copy_ordinal IS NULL"), 1);
        assert_eq!(count(&path, "SELECT count(*) FROM reference_overrides"), 1);
    }
}
