// codechi:test rit
use super::package_manager_prefix::package_manager_prefix;
use std::path::Path;

#[test]
fn zut_package_prefix_requires_path_components() {
    for (path, expected) in [
        ("/opt/homebrew/bin/ccting", Some("/opt/homebrew")),
        ("/usr/local/bin/ccting", Some("/usr/local")),
        ("/home/linuxbrew/.linuxbrew/bin/ccting", Some("/home/linuxbrew/.linuxbrew")),
        ("/usr/localx/bin/ccting", None),
        ("/opt/homebrewed/bin/ccting", None),
        ("/home/linuxbrew/.linuxbrewx/bin/ccting", None),
        ("/home/user/ccting", None),
    ] { assert_eq!(package_manager_prefix(Path::new(path)), expected, "{path}"); }
}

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
