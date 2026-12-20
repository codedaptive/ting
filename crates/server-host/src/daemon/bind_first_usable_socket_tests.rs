// codechi:test rit
#![cfg(unix)]

use super::bind_first_usable_socket;
use ::shared::test_repo::TempDir;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};

mod integration {
    use super::*;

    #[test]
    fn preserves_a_live_socket_and_replaces_a_stale_one_privately() {
        for live in [true, false] {
            let tmp = TempDir::new("bind");
            let first = tmp.join("a.sock");
            let listener = UnixListener::bind(&first).unwrap();
            let original = std::fs::metadata(&first).unwrap();
            if !live {
                drop(listener);
            }
            assert!(first.exists());
            let result = bind_first_usable_socket(&[first.clone(), tmp.join("b.sock")]);
            if live {
                assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::AddrInUse);
                assert_eq!(std::fs::metadata(&first).unwrap().ino(), original.ino());
            } else {
                let (_listener, bound) = result.unwrap();
                assert_eq!(bound, first);
                assert_eq!(std::fs::metadata(&bound).unwrap().permissions().mode() & 0o777, 0o600);
                UnixStream::connect(&bound).unwrap();
            }
        }
    }
}

#[test]
fn preserves_non_socket_candidates_and_binds_the_fallback() {
    let tmp = TempDir::new("bind");
    let file = tmp.join("file");
    let link = tmp.join("link");
    let dir = tmp.join("dir");
    let stale = tmp.join("stale");
    let fallback = tmp.join("b.sock");
    std::fs::write(&file, "keep").unwrap();
    drop(UnixListener::bind(&stale).unwrap());
    std::os::unix::fs::symlink(stale, &link).unwrap();
    std::fs::create_dir(&dir).unwrap();
    let (_listener, bound) = bind_first_usable_socket(&[
        file.clone(), link.clone(), dir.clone(), fallback.clone(),
    ]).unwrap();
    assert!(file.is_file());
    assert!(link.is_symlink());
    assert!(dir.is_dir());
    assert_eq!(bound, fallback);
}

#[test]
fn moves_past_a_path_that_cannot_hold_a_socket() {
    let tmp = TempDir::new("rel");
    let unusable = tmp.join("no/such/dir/a.sock");
    let fallback = tmp.join("b.sock");
    let (_listener, bound) = bind_first_usable_socket(&[unusable, fallback.clone()]).unwrap();
    assert_eq!(bound, fallback);
    assert!(bind_first_usable_socket(&[tmp.join("x/y.sock")]).is_err());
    assert!(bind_first_usable_socket(&[]).is_err());
}
