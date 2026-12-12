#[cfg(unix)]
mod integration {
    use super::super::package_manager_prefix_among::package_manager_prefix_among;
    use shared::test_support::TempDir;

    #[test]
    fn zit_a_path_through_a_link_matches_the_prefix_it_resolves_into() {
        let t = TempDir::new("package-manager-prefix-among");
        let prefix = t.join("prefix");
        let sibling = t.join("prefixx");
        std::fs::create_dir_all(prefix.join("bin")).unwrap();
        std::fs::create_dir_all(sibling.join("bin")).unwrap();
        std::fs::write(prefix.join("bin/ccting"), b"").unwrap();
        std::fs::write(sibling.join("bin/ccting"), b"").unwrap();
        let link = t.join("link");
        std::os::unix::fs::symlink(&prefix, &link).unwrap();
        let prefix_label = prefix.to_str().unwrap();
        for (name, exe, expected) in [
            ("link", link.join("bin/ccting"), Some(prefix_label)),
            ("sibling", sibling.join("bin/ccting"), None),
        ] {
            assert_eq!(package_manager_prefix_among(&exe, &[prefix_label]), expected, "{name}");
        }
    }
}
