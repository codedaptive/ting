// codechi:test zit
//! Creation and the initialized-index guard use the requested folder.

mod integration {
    use super::super::create_directory_in;
    use crate::test_dir::TestDir;
    use crate::Store;
    use std::io::ErrorKind;

    #[test]
    fn zit_creates_only_the_requested_uninitialized_folder() {
        for initialized in [None, Some("idx"), Some(".ccting")] {
            let root = TestDir::new("create-directory-in");
            let store = initialized
                .map(|folder| Store::open_writer(&root.join(folder).join("ccting.db")).unwrap());
            let result = create_directory_in(root.path(), Some("idx"));
            if initialized == Some("idx") {
                assert_eq!(result.unwrap_err().kind(), ErrorKind::AlreadyExists);
                assert!(!root.join("idx/.gitignore").exists());
            } else {
                result.unwrap();
                assert!(root.join("idx").is_dir());
                let ignore = std::fs::read_to_string(root.join("idx/.gitignore")).unwrap();
                assert!(ignore.lines().any(|line| line == "*"));
            }
            assert_eq!(
                root.join(".ccting").exists(),
                initialized == Some(".ccting")
            );
            drop(store);
        }
    }
}
