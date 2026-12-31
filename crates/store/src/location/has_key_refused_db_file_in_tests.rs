// codechi:test zit

mod integration {
    use super::super::has_key_refused_db_file_in;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_has_key_refused_db_file_in_leaves_a_rollback_mode_file_in_rollback_mode() {
        let root = TestDir::new("key-refused-in-rollback");
        let path = root.join("idx/ccting.db");
        let wal = root.join("idx/ccting.db-wal");
        std::fs::create_dir(root.join("idx")).unwrap();
        drop(crate::Store::open_writer(&path).unwrap());
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA journal_mode=DELETE")
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap()[18..20], [1, 1], "fixture");
        assert!(!wal.exists(), "fixture");
        let refused = has_key_refused_db_file_in(root.path(), Some("idx"));
        let header = std::fs::read(&path).unwrap()[18..20].to_vec();
        assert_eq!(
            (refused, header, wal.exists()),
            (false, vec![1, 1], false),
            "(key refused, header 18..20, -wal exists)"
        );
    }

    #[test]
    fn zit_probes_the_requested_folder() {
        let root = TestDir::new("key-refused-in");
        std::fs::create_dir(root.join("idx")).unwrap();
        std::fs::write(root.join("idx/ccting.db"), b"hello").unwrap();
        for (folder, expected) in [(Some("idx"), true), (None, false), (Some(".ccting"), false)] {
            assert_eq!(
                has_key_refused_db_file_in(root.path(), folder),
                expected,
                "{folder:?}"
            );
            if !expected {
                assert!(!root.join(".ccting").exists(), "{folder:?}");
            }
        }
    }
}
