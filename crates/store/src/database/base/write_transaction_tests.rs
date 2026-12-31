// codechi:test zit
//! `Store::write_transaction`: after a failed `COMMIT` the store is out of the transaction and the next write
//! commits (the Kit lowers its transaction depth before `COMMIT` runs).

mod integration {
    use crate::database::test_store::file;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::database::StoreError;
    use crate::HideCauses;

    /// A second, raw connection adds a table whose foreign key to `nodes(id)` is checked only at `COMMIT`, and a row
    /// in it pinning node `id`. Deleting that node then fails at `COMMIT`, not at the `DELETE`: the only failed commit
    /// a test can force through the Kit's own calls.
    fn pin_node_until_commit(db: &std::path::Path, id: &str) {
        let raw = rusqlite::Connection::open(db).expect("a raw connection");
        raw.execute_batch(
            "CREATE TABLE pin (node TEXT REFERENCES nodes(id) DEFERRABLE INITIALLY DEFERRED)",
        )
        .expect("create the pin table");
        raw.execute("INSERT INTO pin (node) VALUES (?1)", [id])
            .expect("pin the node");
    }

    fn write_one(store: &Store, id: &str, path: &str) -> Result<(), StoreError> {
        let nodes = [node(id, id, path, 1)];
        let files = [file(path, "h")];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                files: &files,
                ..StoreBatch::default()
            })
            .map(|_| ())
    }

    #[test]
    fn zit_the_write_after_a_failed_commit_succeeds_and_the_failed_one_is_undone() {
        let (dir, store) = writer("failed-commit");
        let db = dir.join(".ccting/ccting.db");
        write_one(&store, "n1", "a.ts").expect("first write");
        pin_node_until_commit(&db, "n1");

        let failed = store.delete_file_rows("a.ts");
        assert!(
            matches!(failed, Err(StoreError::Kit(_))),
            "the commit fails: {failed:?}"
        );
        write_one(&store, "n2", "b.ts").expect("the next write commits");

        let reader = Store::open_reader(&db).expect("a reader");
        assert!(reader.node_by_id("n1").expect("read").is_some());
        assert!(reader.node_by_id("n2").expect("read").is_some());
        assert!(reader.file_by_path("a.ts").expect("read").is_some());
    }

    #[test]
    fn zit_a_failed_commit_leaves_the_writer_able_to_delete_and_park() {
        let (dir, store) = writer("failed-commit-again");
        let db = dir.join(".ccting/ccting.db");
        write_one(&store, "n1", "a.ts").expect("first write");
        write_one(&store, "n3", "c.ts").expect("second write");
        pin_node_until_commit(&db, "n1");

        assert!(store.delete_file_rows("a.ts").is_err());
        assert!(
            store.delete_file_rows("a.ts").is_err(),
            "fails again, cleanly"
        );
        assert_eq!(store.delete_file_rows("c.ts").expect("delete"), 1);
        assert_eq!(store.park_references(&[], &HideCauses::new()).expect("park"), 0);
        assert_eq!(store.counts().expect("counts").nodes, 1);
    }

    /// A raw connection adds a trigger that aborts any insert of node `id`: a batch holding it fails part way through
    /// its work and is rolled back.
    fn refuse_node(db: &std::path::Path, id: &str) {
        let raw = rusqlite::Connection::open(db).expect("a raw connection");
        raw.execute_batch(&format!(
            "CREATE TRIGGER refuse BEFORE INSERT ON nodes WHEN NEW.id = '{id}' \
             BEGIN SELECT RAISE(ABORT, 'refused'); END"
        ))
        .expect("create the trigger");
    }

    #[test]
    fn zit_a_rolled_back_or_failed_commit_leaves_the_revision_where_it_was() {
        let (dir, store) = writer("revision-rollback");
        let db = dir.join(".ccting/ccting.db");
        write_one(&store, "n1", "a.ts").expect("first write");
        let committed = store.revision().expect("read");

        refuse_node(&db, "boom");
        let nodes = [node("n2", "n2", "b.ts", 1), node("boom", "boom", "b.ts", 2)];
        let rolled_back = store.write_batch(&StoreBatch {
            nodes: &nodes,
            ..StoreBatch::default()
        });
        assert!(rolled_back.is_err(), "{rolled_back:?}");
        assert!(
            store.node_by_id("n2").expect("read").is_none(),
            "rolled back"
        );
        assert_eq!(store.revision().expect("read"), committed);

        pin_node_until_commit(&db, "n1");
        assert!(store.delete_file_rows("a.ts").is_err(), "the commit fails");
        assert_eq!(store.revision().expect("read"), committed);
        write_one(&store, "n3", "c.ts").expect("the next write commits");
        assert_eq!(store.revision().expect("read"), committed + 1);
    }
}
