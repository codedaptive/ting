// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, seeded};
    use crate::{Store, StoreBatch, StoreError};

    #[test]
    fn zit_write_batch_with_metadata() {
        for case in ["success", "stamp-fails", "row-fails", "reader", "empty"] {
            let (_dir, writer) = seeded(case);
            let raw = rusqlite::Connection::open(writer.path()).unwrap();
            match case {
                "stamp-fails" => raw.execute_batch("CREATE TRIGGER fail_stamp BEFORE INSERT ON project_metadata WHEN NEW.key='second' BEGIN SELECT RAISE(ABORT, 'stamp'); END;").unwrap(),
                "row-fails" => raw.execute_batch("CREATE TRIGGER fail_node BEFORE INSERT ON nodes WHEN NEW.id='new' BEGIN SELECT RAISE(ABORT, 'node'); END;").unwrap(),
                _ => (),
            }
            let revision = writer.revision().unwrap();
            let content = writer.content_revision().unwrap();
            let nodes = [node("new", "new", "new.ts", 1)];
            let files = [file("new.ts", "new-hash")];
            let batch = if case == "empty" { StoreBatch::default() } else {
                StoreBatch { nodes: &nodes, files: &files, ..Default::default() }
            };
            let reader = Store::open_reader(writer.path()).unwrap();
            let store = if case == "reader" { &reader } else { &writer };
            let result = store.write_batch_with_metadata(&batch, &[("first", "one"), ("second", "two")], 42);
            match case {
                "success" | "empty" => assert!(result.is_ok(), "{case}: {result:?}"),
                "reader" => assert!(matches!(result, Err(StoreError::ReadOnly))),
                _ => assert!(result.is_err(), "{case}"),
            }
            let committed = case == "success" || case == "empty";
            assert_eq!(writer.revision().unwrap(), revision + u64::from(committed), "{case}");
            assert_eq!(writer.content_revision().unwrap(), content + u64::from(case == "success"), "{case}");
            assert_eq!(writer.node_by_id("new").unwrap().map(|n| n.name), (case == "success").then(|| "new".into()), "{case}");
            assert_eq!(writer.file_by_path("new.ts").unwrap().map(|f| f.content_hash), (case == "success").then(|| "new-hash".into()), "{case}");
            for (key, value) in [("first", "one"), ("second", "two")] {
                assert_eq!(writer.metadata(key).unwrap(), committed.then(|| value.into()), "{case}: {key}");
                let stamp: Option<i64> = raw.query_row("SELECT updated_at FROM project_metadata WHERE key=?1", [key], |r| r.get(0)).optional().unwrap();
                assert_eq!(stamp, committed.then_some(42), "{case}: {key}");
            }
        }
    }

    use rusqlite::OptionalExtension;
}
