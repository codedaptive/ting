// codechi:test zit
//! A foreign database is classified in the requested folder.

mod integration {
    use super::super::has_foreign_db_file_in;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_probes_the_requested_folder() {
        let root = TestDir::new("foreign-in");
        std::fs::create_dir(root.join("idx")).unwrap();
        std::fs::write(root.join("idx/ccting.db"), b"not a SQLite database").unwrap();
        for (folder, expected) in [("idx", true), (".ccting", false)] {
            assert_eq!(
                has_foreign_db_file_in(root.path(), Some(folder)),
                expected,
                "{folder}"
            );
        }
    }
}
