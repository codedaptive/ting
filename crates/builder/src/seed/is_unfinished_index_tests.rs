// codechi:test rit
//! Tests of `is_unfinished_index`. They open a real SQLite database in a temporary folder, so
//! they are integration tests.

pub(super) mod integration {
    use std::path::Path;

    use index::INDEX_STATE_KEY;
    use repo_state::git::temp_dir;
    use store::location::database_path;
    use store::Store;

    use super::super::is_unfinished_index;

    /// Writes the index of `root`, with `state` as its `index_state`, or with no state row.
    pub(in super::super) fn index_with_state(root: &Path, state: Option<&str>) {
        let store = Store::open_writer(&database_path(root)).unwrap();
        if let Some(state) = state {
            store.set_metadata(INDEX_STATE_KEY, state, 1).unwrap();
        }
        store.close().unwrap();
    }

    /// Writes `bytes` as the database file of `root`; empty bytes are a build killed before its schema.
    pub(in super::super) fn database_file(root: &Path, bytes: &[u8]) {
        let db = database_path(root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(db, bytes).unwrap();
    }

    #[test]
    fn zit_is_unfinished_index_is_true_only_before_the_schema() {
        let rows: [(&str, fn(&Path), bool); 8] = [
            ("no file", |_| {}, true),
            ("schema with indexing state", |root| index_with_state(root, Some("indexing")), false),
            ("schema with complete state", |root| index_with_state(root, Some("complete")), false),
            ("schema with no state row", |root| index_with_state(root, None), false),
            ("0-byte file", |root| database_file(root, b""), true),
            ("not SQLite", |root| database_file(root, b"this file is plain text, not a SQLite database\n"), false),
            ("directory", |root| std::fs::create_dir_all(database_path(root)).unwrap(), false),
            ("SQLite with no store version", |root| {
                let db = database_path(root);
                std::fs::create_dir_all(db.parent().unwrap()).unwrap();
                rusqlite::Connection::open(db)
                    .unwrap()
                    .execute_batch("CREATE TABLE fixture(x INTEGER); INSERT INTO fixture VALUES (1);")
                    .unwrap();
            }, true),
        ];
        let mut failed = Vec::new();
        for (row, (name, setup, expected)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("unfinished-index-{row}"));
            setup(&root);
            let got = is_unfinished_index(&database_path(&root));
            if got != expected {
                failed.push(format!("{name}: expected {expected}, got {got}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[cfg(unix)]
    #[test]
    fn zit_is_unfinished_index_treats_a_broken_symlink_as_unfinished() {
        let root = temp_dir("unfinished-index-broken-symlink");
        let db = database_path(&root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(root.join("missing-target"), &db).unwrap();
        assert!(is_unfinished_index(&db));
    }
}
