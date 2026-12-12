#![cfg(unix)]
// codechi:test rit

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
fn moves_past_a_path_that_cannot_hold_a_socket() {
    let tmp = TempDir::new("rel");
    let unusable = tmp.join("no/such/dir/a.sock");
    let fallback = tmp.join("b.sock");
    let (_listener, bound) = bind_first_usable_socket(&[unusable, fallback.clone()]).unwrap();
    assert_eq!(bound, fallback);
    assert!(bind_first_usable_socket(&[tmp.join("x/y.sock")]).is_err());
    assert!(bind_first_usable_socket(&[]).is_err());
}
