// codechi:test zit
//! `in_transaction`: work commits or rolls back as one transaction.

mod integration {
    use std::cell::Cell;
    use std::path::Path;

    use persistence_kit::TypedValue;

    use crate::database::base::in_transaction::in_transaction;
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{node, writer};
    use crate::database::{Store, StoreError};
    use crate::row::{node_to_columns, storage_values};

    fn insert_node(store: &Store, id: &str) -> Result<(), StoreError> {
        let mut values = storage_values(node_to_columns(&node(id, id, "x.ts", 1)).expect("encodes"));
        values.insert("name_lower".into(), TypedValue::Text(id.into()));
        store.rows().insert("nodes", values).map_err(StoreError::Kit)?;
        Ok(())
    }

    fn pin_node_until_commit(db: &Path, id: &str) {
        let raw = rusqlite::Connection::open(db).expect("a raw connection");
        raw.execute_batch(
            "CREATE TABLE pin (node TEXT REFERENCES nodes(id) DEFERRABLE INITIALLY DEFERRED)",
        )
        .expect("create the pin table");
        raw.execute("INSERT INTO pin (node) VALUES (?1)", [id])
            .expect("pin the node");
    }

    #[test]
    fn an_error_rolls_back_every_write_of_the_transaction() {
        let (dir, store) = writer("tx-rollback");
        let hooks = Cell::new(0);
        let result: Result<(), StoreError> = in_transaction(
            store.storage().as_ref(),
            || {
                insert_node(&store, "x")?;
                Err(StoreError::ReadOnly)
            },
            || hooks.set(hooks.get() + 1),
        );
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert_eq!(store.counts().expect("counts").nodes, 0);
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).expect("reader");
        assert!(reader.node_by_id("x").expect("read").is_none());
        assert_eq!(hooks.get(), 0);
    }

    #[test]
    fn success_commits_and_returns_the_value() {
        let (dir, store) = writer("tx-commit");
        let hooks = Cell::new(0);
        let value = in_transaction(
            store.storage().as_ref(),
            || {
                insert_node(&store, "x")?;
                Ok(7)
            },
            || hooks.set(hooks.get() + 1),
        )
        .expect("commit");
        assert_eq!(value, 7);
        assert_eq!(hooks.get(), 0);
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).expect("reader");
        assert_eq!(reader.node_by_id("x").expect("read"), Some(node("x", "x", "x.ts", 1)));
    }

    #[test]
    fn failed_commit_calls_the_hook_once_and_returns_the_kit_error() {
        let (dir, store) = writer("tx-failed-commit");
        insert_node(&store, "pinned").expect("seed node");
        pin_node_until_commit(&dir.join(".ccting/ccting.db"), "pinned");
        let hooks = Cell::new(0);
        let result = in_transaction(
            store.storage().as_ref(),
            || {
                let deleted = store.rows().delete("nodes", &text_eq("nodes", "id", "pinned"))
                    .map_err(StoreError::Kit)?;
                assert_eq!(deleted, 1, "deletion must succeed before commit");
                Ok(())
            },
            || hooks.set(hooks.get() + 1),
        );
        assert!(matches!(result, Err(StoreError::Kit(_))), "{result:?}");
        assert_eq!(hooks.get(), 1);
    }
}
