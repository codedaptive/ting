use std::fs;
use std::path::Path;

use shared_paths::sensitive_path::validate_project_path_with_home;
use shared::test_support::TempDir;

use tool_support_registry::refuse_sensitive_path;

#[cfg(unix)]
#[test]
fn existing_link_to_sensitive_home_names_link_and_target() {
    use std::os::unix::fs::symlink;
    let home = TempDir::new("refuse-link-home");
    let ssh = home.join(".ssh");
    fs::create_dir(&ssh).unwrap();
    let link = home.join("ssh-link");
    symlink(&ssh, &link).unwrap();
    let answer = refuse_sensitive_path(&link, None, |p| validate_project_path_with_home(p, Some(&home.path)));
    assert_eq!(
        answer,
        Some(format!(
            "Refusing to operate on sensitive directory: {} (resolves to {})",
            link.display(),
            ssh.canonicalize().unwrap().display()
        ))
    );
}

#[test]
fn missing_path_refuses_the_selected_sensitive_index_root() {
    let home = TempDir::new("refuse-root-home");
    let root = home.join(".config");
    fs::create_dir(&root).unwrap();
    let missing = root.join("no-such-dir");
    let selected = Some(root.as_path());
    assert_eq!(
        refuse_sensitive_path(&missing, selected.as_deref(), |p| {
            validate_project_path_with_home(p, Some(&home.path))
        }),
        Some(format!("Refusing to operate on sensitive directory: {}", root.display()))
    );
}

#[test]
fn existing_file_gets_exactly_its_sensitive_folders_answer() {
    let home = TempDir::new("refuse-file-home");
    let ssh = home.join(".ssh");
    fs::create_dir(&ssh).unwrap();
    let file = ssh.join("known_hosts");
    fs::write(&file, "host\n").unwrap();
    let validate = |p: &Path| validate_project_path_with_home(p, Some(&home.path));
    let folder = refuse_sensitive_path(&ssh, None, validate);
    assert_eq!(folder, Some(format!("Refusing to operate on sensitive directory: {}", ssh.display())));
    assert_eq!(refuse_sensitive_path(&file, None, validate), folder);
}

#[test]
fn ordinary_indexed_root_is_allowed() {
    let home = TempDir::new("refuse-normal-home");
    let project = home.join("project");
    fs::create_dir(&project).unwrap();
    let root = Some(project.as_path());
    assert_eq!(
        refuse_sensitive_path(&project, root.as_deref(), |p| {
            validate_project_path_with_home(p, Some(&home.path))
        }),
        None
    );
}

#[test]
fn missing_path_without_index_is_allowed() {
    let home = TempDir::new("refuse-missing-home");
    let missing = home.join("no-such-dir");
    let root: Option<std::path::PathBuf> = None;
    assert_eq!(
        refuse_sensitive_path(&missing, root.as_deref(), |p| {
            validate_project_path_with_home(p, Some(&home.path))
        }),
        None
    );
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
#[test]
fn case_variant_sensitive_home_is_refused() {
    let home = TempDir::new("refuse-case-home");
    let upper = home.join(".SSH");
    fs::create_dir(&upper).unwrap();
    assert_eq!(
        refuse_sensitive_path(&upper, None, |p| { validate_project_path_with_home(p, Some(&home.path)) }),
        Some(format!("Refusing to operate on sensitive directory: {}", upper.display()))
    );
}
