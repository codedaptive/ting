// codechi:test zit
//! `classify_db_file` names each kind of file at a database path, leaves a missing path missing, an empty file empty
//! with no data in its WAL, and a rollback-journal file's main file byte-identical.

mod integration {
    use crate::location::{classify_db_file, DbFileKind};
    use crate::test_dir::TestDir;
    use rusqlite::Connection;
    use std::fs;
    use std::io::ErrorKind;

    #[test]
    fn zit_classifies_db_files_without_modifying_them() {
        let root = TestDir::new("classify-db-file");
        let missing = root.join("missing.db");
        let foreign = root.join("foreign.db");
        let empty = root.join("empty.db");
        let rollback = root.join("rollback.db");
        let store = root.join("store.db");

        fs::write(&foreign, b"this is not a sqlite database at all, just text").unwrap();
        fs::write(&empty, b"").unwrap();
        Connection::open(&rollback)
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x INTEGER); INSERT INTO fixture VALUES (1);")
            .unwrap();
        let rollback_before = fs::read(&rollback).unwrap();
        drop(crate::Store::open_writer(&store).unwrap());

        for (case, path, expected) in [
            ("missing", &missing, DbFileKind::NoFile),
            ("foreign", &foreign, DbFileKind::NotSqlite),
            ("empty", &empty, DbFileKind::NoStoreVersion),
            ("rollback", &rollback, DbFileKind::NoStoreVersion),
            (
                "store",
                &store,
                DbFileKind::StoreVersion(crate::schema::STORE_SCHEMA_VERSION),
            ),
        ] {
            assert_eq!(classify_db_file(path).unwrap(), expected, "{case}");
        }

        assert!(!missing.exists(), "missing: file was created");
        assert_eq!(fs::metadata(&empty).unwrap().len(), 0, "empty: file changed");
        match fs::metadata(root.join("empty.db-wal")) {
            Ok(metadata) => assert_eq!(metadata.len(), 0, "empty: WAL contains data"),
            Err(error) => assert_eq!(error.kind(), ErrorKind::NotFound, "empty: WAL metadata"),
        }
        assert_eq!(fs::read(&rollback).unwrap(), rollback_before, "rollback: main file changed");
    }
}
