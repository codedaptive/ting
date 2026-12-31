// codechi:test rit
mod integration {
    use super::super::is_link_to::is_link_to;
    use shared::test_support::TempDir;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    #[cfg(unix)]
    #[test]
    fn zit_link_to_the_target_is_true() {
        let t = TempDir::new("is-link-to-target");
        symlink(t.join("target"), t.join("link")).unwrap();
        assert!(is_link_to(&t.join("link"), Some(&t.join("target"))));
    }

    #[cfg(unix)]
    #[test]
    fn zit_link_elsewhere_is_false() {
        let t = TempDir::new("is-link-to-elsewhere");
        symlink(t.join("elsewhere"), t.join("link")).unwrap();
        assert!(!is_link_to(&t.join("link"), Some(&t.join("target"))));
    }

    #[test]
    fn zit_regular_file_is_false() {
        let t = TempDir::new("is-link-to-file");
        std::fs::write(t.join("link"), b"x").unwrap();
        assert!(!is_link_to(&t.join("link"), Some(&t.join("link"))));
    }

    #[cfg(unix)]
    #[test]
    fn zit_no_recorded_target_is_false() {
        let t = TempDir::new("is-link-to-none");
        symlink(t.join("target"), t.join("link")).unwrap();
        assert!(!is_link_to(&t.join("link"), None));
    }

    #[test]
    fn zit_missing_path_is_false() {
        let t = TempDir::new("is-link-to-missing");
        assert!(!is_link_to(&t.join("link"), Some(&t.join("target"))));
    }
}
