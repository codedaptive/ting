#[cfg(unix)]
mod integration {
    use super::super::package_manager_prefix::package_manager_prefix;
    use shared::test_support::TempDir;

    #[test]
    fn zit_path_through_a_link_to_a_prefix_matches_it() {
        let t = TempDir::new("package-manager-prefix");
        let link = t.join("brew");
        std::os::unix::fs::symlink("/usr/local", &link).unwrap();
        assert_eq!(package_manager_prefix(&link), Some("/usr/local"));
    }
}
