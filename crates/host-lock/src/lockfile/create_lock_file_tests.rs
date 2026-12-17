// codechi:test rit
use super::create_lock_file;
use super::create_lock_file::create_exclusively;
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn only_the_first_create_wins_and_leaves_the_whole_record_and_no_temp_file() {
    let tmp = TempDir::new("create-lock");
    let lock = tmp.join("writer.pid");
    assert!(create_lock_file(&lock, "first\n").unwrap());
    assert!(!create_lock_file(&lock, "second\n").unwrap());
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "first\n");
    #[cfg(unix)]
    assert_eq!(
        std::fs::metadata(&lock).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
}

#[test]
fn the_no_hard_link_create_writes_the_whole_body_once_and_never_overwrites() {
    let tmp = TempDir::new("create-exclusively");
    let lock = tmp.join("writer.pid");
    assert!(create_exclusively(&lock, "first\n").unwrap());
    assert!(!create_exclusively(&lock, "second\n").unwrap());
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "first\n");
    #[cfg(unix)]
    assert_eq!(
        std::fs::metadata(&lock).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn a_missing_directory_is_an_error() {
    let tmp = TempDir::new("create-lock-missing");
    assert!(create_lock_file(&tmp.join("no/such/writer.pid"), "x").is_err());
}

#[cfg(windows)]
mod integration {
    use super::*;
    use crate::owner_only::{current_user_sid, path_owner_and_dacl};

    #[test]
    fn zit_the_lock_is_owned_by_and_admits_only_the_current_user() {
        let tmp = TempDir::new("create-lock-acl");
        let sid = current_user_sid().unwrap();
        // GA may be stored mapped to FILE_ALL_ACCESS (FA); either is the one ACE allowing the user everything.
        let expected = [format!("D:P(A;;GA;;;{sid})"), format!("D:P(A;;FA;;;{sid})")];
        type Create = fn(&std::path::Path, &str) -> std::io::Result<bool>;
        let creates: [(&str, Create); 2] = [
            ("create_lock_file", create_lock_file),
            ("create_exclusively", create_exclusively),
        ];
        for (case, create) in creates {
            let lock = tmp.join(case);
            assert!(create(&lock, "1\n").unwrap(), "{case}");
            let (owned_by_user, dacl) = path_owner_and_dacl(&lock);
            assert!(owned_by_user, "{case}: the owner is not the current user, {sid}");
            assert!(expected.contains(&dacl), "{case}: {dacl}");
        }
    }
}
