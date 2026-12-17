// codechi:test rit
use super::write_exclusive_temp;
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn writes_a_fresh_private_file_beside_the_target_each_call() {
    let tmp = TempDir::new("excl-temp");
    let target = tmp.join("server.pid");
    let a = write_exclusive_temp(&target, "one").unwrap();
    let b = write_exclusive_temp(&target, "two").unwrap();
    assert_ne!(a, b);
    assert_eq!(a.parent(), Some(tmp.path.as_path()));
    assert!(a.to_str().unwrap().starts_with(target.to_str().unwrap()));
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "one");
    #[cfg(unix)]
    assert_eq!(
        std::fs::metadata(&b).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(!target.exists());
}

#[cfg(windows)]
mod integration {
    use super::*;
    use crate::owner_only::{current_user_sid, path_owner_and_dacl};

    #[test]
    fn zit_the_temp_file_is_owned_by_and_admits_only_the_current_user() {
        let tmp = TempDir::new("excl-temp-acl");
        let path = write_exclusive_temp(&tmp.join("server.pid"), "1").unwrap();
        let sid = current_user_sid().unwrap();
        let (owned_by_user, dacl) = path_owner_and_dacl(&path);
        assert!(owned_by_user, "the owner is not the current user, {sid}");
        // GA may be stored mapped to FILE_ALL_ACCESS (FA); either is the one ACE allowing the user everything.
        let expected = [format!("D:P(A;;GA;;;{sid})"), format!("D:P(A;;FA;;;{sid})")];
        assert!(expected.contains(&dacl), "{dacl}");
    }
}
