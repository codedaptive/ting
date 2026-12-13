use shared::test_support::TempDir;
use shared_paths::{
    canonical_path,
    sensitive_path::{
        sensitive_directory_refusal_with_home as refusal, validate_project_path_with_home as validate,
    },
};
use std::fs;

#[test]
fn sensitive_trees_take_priority_over_missing_paths_and_match_whole_components() {
    let tmp = TempDir::new("validation");
    let home = canonical_path(&tmp.path);
    for dir in [".ssh", ".aws", ".gnupg", ".config"] {
        let path = home.join(dir).join("missing");
        let message = format!("Refusing to operate on sensitive directory: {}", path.display());
        assert_eq!(validate(&path, Some(&home)), Some(message));
    }
    let sibling = home.join(".ssh-backup");
    fs::create_dir(&sibling).unwrap();
    assert_eq!(validate(&sibling, Some(&home)), None);
    assert!(validate(&home.join("gone"), Some(&home))
        .unwrap()
        .contains("not accessible"));
    fs::write(home.join("file"), "x").unwrap();
    assert!(validate(&home.join("file"), Some(&home))
        .unwrap()
        .contains("not a directory"));
    #[cfg(any(target_os = "macos", windows))]
    assert!(refusal(&home.join(".SSH"), Some(&home)).is_some());
}

#[cfg(unix)]
#[test]
fn system_refusals_name_the_requested_path_and_its_real_target() {
    let tmp = TempDir::new("system-link");
    let link = tmp.join("link");
    std::os::unix::fs::symlink("/etc", &link).unwrap();
    let target = canonical_path("/etc".as_ref());
    assert_eq!(
        refusal(&link, None),
        Some(format!(
            "Refusing to operate on sensitive system directory: {} (resolves to {})",
            link.display(),
            target.display()
        ))
    );
    for path in ["/", "/ETC", target.to_str().unwrap()] {
        assert!(refusal(path.as_ref(), None).is_some(), "{path}");
    }
}

#[cfg(unix)]
#[test]
fn linked_homes_and_linked_private_directories_protect_the_real_tree() {
    use std::os::unix::fs::symlink;
    let tmp = TempDir::new("home-links");
    let home = tmp.join("home");
    let alias = tmp.join("alias");
    let config = tmp.join("settings");
    fs::create_dir_all(home.join(".ssh")).unwrap();
    fs::create_dir_all(config.join("editor")).unwrap();
    symlink(&home, &alias).unwrap();
    symlink(&config, home.join(".config")).unwrap();
    symlink(&config, tmp.join("other")).unwrap();
    for path in [home.join(".ssh"), alias.join(".ssh"), config, tmp.join("other/editor")] {
        assert!(refusal(&path, Some(&alias)).is_some(), "{}", path.display());
    }
    assert_eq!(refusal(&home.join(".ssh"), Some(&tmp.join("another"))), None);
}

#[cfg(windows)]
#[test]
fn verbatim_system_paths_are_checked_without_the_namespace_prefix() {
    assert!(refusal(r"\\?\C:\Windows".as_ref(), None).is_some());
}
