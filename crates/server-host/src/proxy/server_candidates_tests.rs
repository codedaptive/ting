// codechi:test rit
use super::server_candidates;
use crate::daemon::ServerLock;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;

fn lock(paths: &ServerPaths, socket: &str, state_id: &str) -> String {
    ServerLock {
        pid: 1,
        version: "1".into(),
        socket_path: socket.into(),
        started_at: 0,
        state_dir: paths.state_dir.display().to_string(),
        state_id: state_id.into(),
    }
    .encode()
}

#[test]
fn the_locked_socket_leads_and_no_socket_is_listed_twice() {
    let tmp = TempDir::new("candidates");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    assert_eq!(server_candidates(&paths), paths.sockets);
    std::fs::write(
        &paths.pid_file,
        lock(&paths, "/elsewhere.sock", &paths.state_id),
    )
    .unwrap();
    let mut want = vec!["/elsewhere.sock".into()];
    want.extend(paths.sockets.clone());
    assert_eq!(server_candidates(&paths), want);
    let first = paths.sockets[0].to_str().unwrap();
    std::fs::write(&paths.pid_file, lock(&paths, first, &paths.state_id)).unwrap();
    assert_eq!(server_candidates(&paths), paths.sockets);
}

#[test]
fn a_copied_lock_naming_another_state_dir_is_not_followed() {
    let tmp = TempDir::new("candidates-copy");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    std::fs::write(&paths.pid_file, lock(&paths, "/elsewhere.sock", "9:9")).unwrap();
    assert_eq!(server_candidates(&paths), paths.sockets);
}
