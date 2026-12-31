// codechi:test zit
//! Foreign means nonempty and specifically rejected by SQLite as NOTADB.

mod integration {
    use super::super::{database_path, has_foreign_db_file};
    use crate::test_dir::TestDir;
    use rusqlite::Connection;

    #[test]
    fn zit_distinguishes_foreign_files_from_missing_empty_sqlite_and_directories() {
        let root = TestDir::new("foreign-classify");
        let path = database_path(root.path());
        assert!(!has_foreign_db_file(root.path()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"").unwrap();
        assert!(!has_foreign_db_file(root.path()));
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
        for foreign in [b"hello".to_vec(), vec![b'x'; 4096]] {
            std::fs::write(&path, &foreign).unwrap();
            assert!(has_foreign_db_file(root.path()));
        }
        std::fs::remove_file(&path).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE nodes(x)")
            .unwrap();
        assert!(!has_foreign_db_file(root.path()));
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(!has_foreign_db_file(root.path()));
    }
}
