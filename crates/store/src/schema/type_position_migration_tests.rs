use super::type_position_migration::type_position_migration;
use persistence_kit::{ColumnType, SchemaOperation};

#[test]
fn zut_version_ten_adds_nullable_type_coordinates() {
    let migration = type_position_migration();
    assert_eq!((migration.from_version, migration.to_version), (9, 10));
    assert_eq!(migration.operations.len(), 2);
    for (operation, name) in migration.operations.iter().zip(["type_line", "type_col"]) {
        let SchemaOperation::AddColumn { table, column } = operation else {
            panic!("expected AddColumn for {name}");
        };
        assert_eq!(table, "unresolved_refs");
        assert_eq!(column.name, name);
        assert_eq!(column.column_type, ColumnType::Int);
        assert!(column.nullable);
    }
}

mod integration {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
    use rusqlite::Connection;
    use shared::{EdgeKind, ReferenceKind, UnresolvedReference};

    use crate::database::Store;
    use crate::test_dir::TestDir;
    use crate::{LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, StoreBatch};

    const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

    #[test]
    fn zit_version_nine_references_gain_null_type_coordinates() {
        let dir = TestDir::new("type-position-v9");
        let path = dir.join("index.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(
            RowKey::nil(),
            BackendConfiguration::Sqlite {
                path: path.to_str().unwrap().to_string(),
                busy_timeout_secs: 1.0,
            },
        ))
        .unwrap();
        let mut schema = crate::schema::store_schema();
        schema.version = 9;
        schema.migrations.retain(|step| step.to_version <= 9);
        schema.tables.iter_mut().find(|t| t.name == "unresolved_refs").unwrap()
            .columns.retain(|c| !matches!(c.name.as_str(), "type_line" | "type_col"));
        kit.open(&schema).unwrap();
        drop(kit);
        Connection::open(&path).unwrap().execute(
            "INSERT INTO unresolved_refs (from_node_id,reference_name,reference_kind,line,col,member_tail) VALUES ('a','x','calls',1,2,'x')",
            [],
        ).unwrap();
        let writer = Store::open_writer(&path).unwrap();
        assert_eq!(writer.schema_version().unwrap(), 10);
        let position: (Option<i64>, Option<i64>) = Connection::open(&path).unwrap().query_row(
            "SELECT type_line, type_col FROM unresolved_refs WHERE reference_name='x'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap();
        assert_eq!(position, (None, None));
        let rows = ReferenceReads::references_from(&writer, "a", &[CALLS]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].type_line, rows[0].type_column), (None, None));
    }

    #[test]
    fn zit_type_positions_round_trip_and_survive_parking_a_base_copy() {
        let dir = TestDir::new("type-position-copy");
        let base = Store::open_writer(&dir.join("base.db")).unwrap();
        let positioned = UnresolvedReference {
            from_node_id: "a".into(),
            reference_name: "Type.member".into(),
            reference_kind: CALLS,
            line: 12,
            column: 8,
            file_path: Some("a.ts".into()),
            language: Some(shared::Language::Typescript),
            candidates: None,
            row_id: None,
            type_line: Some(11),
            type_column: Some(3),
        };
        let plain = UnresolvedReference {
            reference_name: "plain".into(),
            type_line: None,
            type_column: None,
            ..positioned.clone()
        };
        let key = ReferenceKey::from(&positioned);
        base.write_batch(&StoreBatch {
            references: &[positioned, plain],
            ..Default::default()
        }).unwrap();
        let rows = ReferenceReads::references_from(&base, "a", &[CALLS]).unwrap();
        assert_eq!(rows.iter().map(|r| (r.reference_name.as_str(), r.type_line, r.type_column)).collect::<Vec<_>>(),
            [("Type.member", Some(11), Some(3)), ("plain", None, None)]);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(ReferenceWrites::park_references_by_key(&layer, &[key]).unwrap(), 1);
        let failed = ReferenceReads::failed_references_from_nodes(&layer, &["a"], &[CALLS]).unwrap();
        assert_eq!(failed.len(), 1);
        assert_eq!((failed[0].type_line, failed[0].type_column), (Some(11), Some(3)));
    }
}
