// codechi:test zit
//! A schemaless database is classified in the requested folder.

mod integration {
    use super::super::has_schemaless_db_in;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_probes_the_requested_folder() {
        let root = TestDir::new("schemaless-in");
        std::fs::create_dir(root.join("idx")).unwrap();
        std::fs::write(root.join("idx/ccting.db"), b"").unwrap();
        for (folder, expected) in [("idx", true), (".ccting", false)] {
            assert_eq!(
                has_schemaless_db_in(root.path(), Some(folder)),
                expected,
                "{folder}"
            );
        }
    }
}
