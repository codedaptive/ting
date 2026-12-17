// codechi:test zit
//! Project validation with an isolated home (fork security.test.ts:419-570).

use std::fs;

use super::native_real_path::native_real_path;
use super::validate_project_path_with_home as validate;
use crate::test_support::TempDir;

// fork security.test.ts:427-433.
#[test]
fn existing_ordinary_directory_is_allowed() {
    let dir = TempDir::new("validate-normal");
    let home = dir.join("home");
    fs::create_dir(&home).unwrap();
    assert_eq!(validate(&dir.path, Some(&home)), None);
}

// fork security.test.ts:419-433; utils.ts:349-357.
#[test]
fn missing_path_reports_not_accessible() {
    let dir = TempDir::new("validate-missing");
    let path = dir.join("missing");
    assert_eq!(validate(&path, Some(&dir.join("home"))), Some(format!("Path does not exist or is not accessible: {}", path.display())));
}

// fork security.test.ts:419-433; utils.ts:349-355.
#[test]
fn regular_file_reports_not_a_directory() {
    let dir = TempDir::new("validate-file");
    let path = dir.join("file");
    fs::write(&path, b"file").unwrap();
    assert_eq!(validate(&path, Some(&dir.join("home"))), Some(format!("Path is not a directory: {}", path.display())));
}

// fork security.test.ts:508-515; utils.ts:345-357.
#[test]
fn sensitive_missing_path_is_refused_before_existence_check() {
    let dir = TempDir::new("validate-sensitive-missing");
    // The plain spelling, as the fork's temp dir has; on unix TempDir's path already is.
    let home = native_real_path(&dir.path).expect("temp dir resolves").join("home");
    let path = home.join(".ssh").join("missing");
    assert_eq!(validate(&path, Some(&home)), Some(format!("Refusing to operate on sensitive directory: {}", path.display())));
}
