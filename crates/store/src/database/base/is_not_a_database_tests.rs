// codechi:test zit
//! `StoreError::is_not_a_database`: SQLite's NOTADB message, wherever the Kit puts it, and nothing else.

use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::database::StoreError;

fn backend(text: &str) -> StoreError {
    StoreError::Kit(StorageError::BackendError {
        underlying: text.into(),
    })
}

#[test]
fn the_not_a_database_message_is_not_a_database() {
    assert!(backend("file is not a database").is_not_a_database());
    assert!(backend("sqlite pragmas: file is not a database").is_not_a_database());
}

#[test]
fn other_failures_are_not() {
    assert!(!backend("database is locked").is_not_a_database());
    assert!(!backend("sqlite pragmas: database disk image is malformed").is_not_a_database());
    assert!(!StoreError::Kit(StorageError::ConstraintViolation {
        detail: "file is not a database".into()
    })
    .is_not_a_database());
    assert!(!StoreError::ReadOnly.is_not_a_database());
    assert!(!StoreError::NoIndex {
        path: PathBuf::from("/p")
    }
    .is_not_a_database());
    assert!(!StoreError::Unreadable {
        path: PathBuf::from("/p"),
        reason: "file is not a database".into()
    }
    .is_not_a_database());
}

mod integration {
    use crate::database::base::kit_storage::kit_storage;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_a_kit_connection_on_a_file_that_is_not_sqlite_is_not_a_database() {
        let dir = TestDir::new("not-a-database");
        let path = dir.join("filler.db");
        std::fs::write(&path, vec![b'x'; 4096]).unwrap();
        let error = kit_storage(&path, 1.0)
            .err()
            .expect("the Kit's connection fails on a file that is not SQLite");
        assert!(error.is_not_a_database(), "{error:?}");
    }
}
