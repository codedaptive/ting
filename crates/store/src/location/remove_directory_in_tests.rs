// codechi:test zit
//! Removal affects only the requested folder.

mod integration {
    use super::super::remove_directory_in;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_removes_only_the_requested_folder() {
        let root = TestDir::new("remove-directory-in");
        std::fs::create_dir(root.join("idx")).unwrap();
        std::fs::create_dir(root.join(".ccting")).unwrap();
        std::fs::write(root.join(".ccting/keep"), b"keep").unwrap();
        remove_directory_in(root.path(), Some("idx")).unwrap();
        assert!(!root.join("idx").exists());
        assert_eq!(
            std::fs::read(root.join(".ccting/keep")).unwrap(),
            b"keep"
        );
    }
}
