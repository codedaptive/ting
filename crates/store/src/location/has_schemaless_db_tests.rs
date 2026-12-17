// codechi:test zit
//! Empty files and SQLite files whose store version reads as 0 are classified as schemaless.

mod integration {
    use super::super::{database_path, has_schemaless_db};
    use crate::test_dir::TestDir;
    use crate::Store;
    use rusqlite::Connection;

    #[test]
    fn zit_classifies_missing_empty_tableless_schema_and_foreign() {
        let root = TestDir::new("schemaless-classify");
        let path = database_path(root.path());
        assert!(!has_schemaless_db(root.path()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"").unwrap();
        assert!(has_schemaless_db(root.path()));
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
        for foreign in [b"hello".to_vec(), vec![b'x'; 4096]] {
            std::fs::write(&path, &foreign).unwrap();
            assert!(!has_schemaless_db(root.path()));
        }
        std::fs::remove_file(&path).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
            .unwrap();
        assert!(has_schemaless_db(root.path()));
        let store = Store::open_writer(&path).unwrap();
        assert!(!has_schemaless_db(root.path()));
        drop(store);
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(!has_schemaless_db(root.path()));
    }

    #[test]
    fn zit_a_bare_nodes_table_without_a_store_version_is_schemaless() {
        let root = TestDir::new("schemaless-bare-nodes");
        let path = database_path(root.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE nodes(x)")
            .unwrap();
        assert!(has_schemaless_db(root.path()));
    }
}
