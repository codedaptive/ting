use rusqlite::Connection;
use shared::test_support::TempDir as TestDir;
use std::fs;
use std::io::ErrorKind;
use store_location::{classify_db_file, DbFileKind};

#[test]
fn classifies_db_files_without_modifying_them() {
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
    drop(store_connection::Database::open_writer(&store).unwrap());

    for (case, path, expected) in [
        ("missing", &missing, DbFileKind::NoFile),
        ("foreign", &foreign, DbFileKind::NotSqlite),
        ("empty", &empty, DbFileKind::NoStoreVersion),
        ("rollback", &rollback, DbFileKind::NoStoreVersion),
        ("store", &store, DbFileKind::StoreVersion(store_schema::STORE_SCHEMA_VERSION)),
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

#[test]
fn prepare_refuses_an_existing_index_and_discard_leaves_siblings() {
    use store_location::{create_directory_in, database_path_in, remove_database_files};
    let dir = TestDir::new("index-life");
    let root = dir.join("project");
    let folder = Some("idx");
    create_directory_in(&root, folder).unwrap();
    let path = database_path_in(&root, folder);
    let ignore = root.join("idx/.gitignore");
    assert!(fs::read_to_string(&ignore).unwrap().lines().any(|line| line == "*"));
    drop(store_connection::Database::open_writer(&path).unwrap());
    fs::write(&ignore, "keep").unwrap();
    assert_eq!(create_directory_in(&root, folder).unwrap_err().kind(), ErrorKind::AlreadyExists);
    for suffix in ["db-wal", "db-shm"] {
        fs::write(path.with_extension(suffix), "sidecar").unwrap();
    }
    remove_database_files(&path).unwrap();
    remove_database_files(&path).unwrap();
    for suffix in ["db", "db-wal", "db-shm"] {
        assert!(!path.with_extension(suffix).exists());
    }
    assert_eq!(fs::read_to_string(ignore).unwrap(), "keep");
}
