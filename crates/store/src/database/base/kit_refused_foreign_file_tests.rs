// codechi:test zit
//! Classification of a Kit refusal against the file's metadata and readability.

use persistence_kit::StorageError;

use super::kit_refused_foreign_file::kit_refused_foreign_file;
use crate::test_dir::TestDir;

fn backend(text: &str) -> StorageError {
    StorageError::BackendError {
        underlying: text.into(),
    }
}

#[test]
fn ee_key_refusals_on_a_nonempty_readable_file_are_foreign() {
    let dir = TestDir::new("kit-foreign-key");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    for text in [
        "the estate key at /x/db.key cannot be read and no usable backup was found at /h/b (missing). MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to /x/db.key from your own copy, or restore the backup to /h/b, then start again.",
        "install key at /x/db.key is unavailable: <detail>",
        "install key path /x/db.key is occupied (directory), not a key file. ...",
        "install key at /x/db.key is 7 bytes, expected 32",
    ] {
        assert!(kit_refused_foreign_file(&backend(text), &path), "{text}");
    }
    let admission = StorageError::BackendUnavailable {
        reason: "the install key at /x/db.key cannot be read for the admission open: missing. The admission open never restores or mints a key; the ordinary open or `mootx01 upgrade` restores it from the backup record.".into(),
    };
    assert!(!kit_refused_foreign_file(&admission, &path));
}

#[test]
fn unrelated_backend_errors_are_not_foreign() {
    let dir = TestDir::new("kit-foreign-text");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    for text in ["sqlite open: disk I/O error", "file is not a database", ""] {
        assert!(!kit_refused_foreign_file(&backend(text), &path), "{text}");
    }
}

#[test]
fn a_non_backend_error_with_key_text_is_not_foreign() {
    let dir = TestDir::new("kit-foreign-variant");
    let path = dir.join("foreign");
    std::fs::write(&path, b"not sqlite").unwrap();
    for detail in ["install key", "estate key"] {
        let error = StorageError::ConstraintViolation {
            detail: detail.into(),
        };
        assert!(!kit_refused_foreign_file(&error, &path));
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
    assert!(!kit_refused_foreign_file(
        &backend("install key at /x/db.key is unavailable: <detail>"),
        &path,
    ));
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
