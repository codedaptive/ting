// codechi:test rit
mod integration {
    use super::super::file_has_digest::file_has_digest;
    use shared::test_support::TempDir;

    const DIGEST_OF_A: &str = "fnv1a64:af63dc4c8601ec8c";

    #[test]
    fn zit_regular_file_with_the_recorded_digest_is_true() {
        let t = TempDir::new("file-has-digest");
        let path = t.join("file");
        std::fs::write(&path, b"a").unwrap();
        assert_eq!(file_has_digest(&path, Some(DIGEST_OF_A)), Ok(true));
    }

    #[test]
    fn zit_wrong_or_missing_digest_is_false() {
        let t = TempDir::new("file-has-digest");
        let path = t.join("file");
        std::fs::write(&path, b"a").unwrap();
        assert_eq!(file_has_digest(&path, Some("fnv1a64:cbf29ce484222325")), Ok(false));
        assert_eq!(file_has_digest(&path, None), Ok(false));
    }

    #[test]
    fn zit_directory_is_false() {
        let t = TempDir::new("file-has-digest");
        let path = t.join("dir");
        std::fs::create_dir(&path).unwrap();
        assert_eq!(file_has_digest(&path, Some(DIGEST_OF_A)), Ok(false));
    }

    #[cfg(unix)]
    #[test]
    fn zit_symlink_to_a_matching_file_is_false() {
        let t = TempDir::new("file-has-digest");
        std::fs::write(t.join("target"), b"a").unwrap();
        let path = t.join("link");
        std::os::unix::fs::symlink(t.join("target"), &path).unwrap();
        assert_eq!(file_has_digest(&path, Some(DIGEST_OF_A)), Ok(false));
    }
}
