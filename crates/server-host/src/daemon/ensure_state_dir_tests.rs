// codechi:test rit
use super::ensure_state_dir;
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn creates_the_directory_and_its_parents_private_to_the_user() {
    let tmp = TempDir::new("ensure-state");
    let dir = tmp.join("a/state");
    ensure_state_dir(&dir).unwrap();
    assert!(dir.is_dir());
    #[cfg(unix)]
    {
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "{mode:o}");
    }
    ensure_state_dir(&dir).unwrap();
}

#[cfg(windows)]
mod integration {
    use super::*;
    use host_lock::owner_only::{current_user_sid, path_owner_and_dacl};

    #[test]
    fn zit_a_file_created_under_the_state_dir_inherits_owner_only_access() {
        let tmp = TempDir::new("ensure-state-acl");
        let dir = tmp.join("a/state");
        ensure_state_dir(&dir).unwrap();
        let record = dir.join("http-port");
        std::fs::write(&record, "1234\n").unwrap();
        let sid = current_user_sid().unwrap();
        // The owner is not asserted: an inherited ACE does not set it, the token's default owner does.
        let (_, dacl) = path_owner_and_dacl(&record);
        let aces: Vec<&str> = dacl
            .split('(')
            .skip(1)
            .map(|ace| ace.trim_end_matches(')'))
            .collect();
        assert!(!aces.is_empty(), "no ACE: {dacl}");
        for ace in aces {
            let fields: Vec<&str> = ace.split(';').collect();
            assert_eq!(fields[0], "A", "not an allow ACE: {dacl}");
            assert!(fields[1].contains("ID"), "not inherited: {dacl}");
            assert!(ace.ends_with(&format!(";;;{sid}")), "names another SID: {dacl}");
        }
    }
}
