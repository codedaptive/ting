// codechi:test zit
use super::kit_refusal_fixtures::{backend, unavailable, ADMISSION_REFUSAL, EE_KEY_REFUSAL};
use super::kit_refused_foreign_file::kit_refused_foreign_file;
use crate::test_dir::TestDir;

#[test]
fn key_refusals_on_a_nonempty_readable_file_are_foreign() {
    let dir = TestDir::new("kit-foreign-key");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    for (error, foreign) in [
        (backend(EE_KEY_REFUSAL), true),
        (unavailable(ADMISSION_REFUSAL), true),
        (backend("sqlite open: disk I/O error"), false),
    ] {
        assert_eq!(kit_refused_foreign_file(&error, &path), foreign, "{error:?}");
    }
}

#[test]
fn a_missing_path_is_not_foreign() {
    let dir = TestDir::new("kit-foreign-missing");
    assert!(!kit_refused_foreign_file(
        &backend("install key at /x/db.key is unavailable: <detail>"),
        &dir.join("missing"),
    ));
}

#[test]
fn an_empty_file_is_not_foreign() {
    let dir = TestDir::new("kit-foreign-empty");
    let path = dir.join("empty");
    std::fs::write(&path, b"").unwrap();
    for error in [
        backend("install key at /x/db.key is unavailable: <detail>"),
        unavailable(ADMISSION_REFUSAL),
    ] {
        assert!(!kit_refused_foreign_file(&error, &path), "{error:?}");
    }
}

#[test]
fn a_directory_is_not_foreign() {
    let dir = TestDir::new("kit-foreign-directory");
    assert!(!kit_refused_foreign_file(
        &backend("install key at /x/db.key is unavailable: <detail>"),
        dir.path(),
    ));
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_is_not_foreign() {
    use std::os::unix::fs::PermissionsExt;

    let uid = std::process::Command::new("id").arg("-u").output().unwrap();
    assert!(uid.status.success());
    if uid.stdout == b"0\n" {
        return;
    }
    let dir = TestDir::new("kit-foreign-unreadable");
    let path = dir.join("unreadable");
    std::fs::write(&path, b"not sqlite").unwrap();
    let original = std::fs::metadata(&path).unwrap().permissions();
    struct Restore(std::path::PathBuf, std::fs::Permissions);
    impl Drop for Restore {
        fn drop(&mut self) {
            std::fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }
    let _restore = Restore(path.clone(), original);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o0)).unwrap();
    assert!(!kit_refused_foreign_file(
        &backend("install key at /x/db.key is unavailable: <detail>"),
        &path,
    ));
}
