#![cfg(unix)]
// codechi:test rit

use super::bind_first_usable_socket;
use ::shared::test_repo::TempDir;
use std::os::unix::fs::PermissionsExt;

#[test]
fn binds_the_first_path_over_a_stale_socket_file_and_makes_it_private() {
    let tmp = TempDir::new("bind");
    let first = tmp.join("a.sock");
    drop(std::os::unix::net::UnixListener::bind(&first).unwrap());
    assert!(first.exists(), "a stale socket file is left behind");
    let (_listener, bound) =
        bind_first_usable_socket(&[first.clone(), tmp.join("b.sock")]).unwrap();
    assert_eq!(bound, first);
    assert_eq!(
        std::fs::metadata(&bound).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn moves_past_a_path_that_cannot_hold_a_socket() {
    let tmp = TempDir::new("bind-relocate");
    let unusable = tmp.join("no/such/dir/a.sock");
    let fallback = tmp.join("b.sock");
    let (_listener, bound) = bind_first_usable_socket(&[unusable, fallback.clone()]).unwrap();
    assert_eq!(bound, fallback);
    assert!(bind_first_usable_socket(&[tmp.join("x/y.sock")]).is_err());
    assert!(bind_first_usable_socket(&[]).is_err());
}
