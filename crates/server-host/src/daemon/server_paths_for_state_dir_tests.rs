// codechi:test rit
use super::ServerPaths;
use ::shared::test_repo::TempDir;

#[cfg(unix)]
#[test]
fn the_state_dir_socket_comes_first_then_the_tmp_fallback_keyed_on_identity() {
    let tmp = TempDir::new("paths");
    let p = ServerPaths::for_state_dir(&tmp.path).unwrap();
    assert_eq!(p.pid_file, tmp.join("server.pid"));
    assert_eq!(p.log_file, tmp.join("server.log"));
    assert_eq!(p.http_port_file, tmp.join("http-port"));
    // The fallback is last even when the lexical state socket path is too long to be included.
    let fallback_path = p.sockets.last().unwrap();
    assert_eq!(fallback_path.parent().unwrap(), std::env::temp_dir());
    let fallback = fallback_path.file_name().unwrap().to_str().unwrap();
    assert!(fallback.starts_with("ccting-server-") && fallback.ends_with(".sock"));
    // The identity hash uses eight digest bytes encoded as sixteen hex characters.
    assert_eq!(fallback.len(), "ccting-server-.sock".len() + 16);
    // Another spelling of the same directory reaches the same fallback socket.
    std::fs::create_dir(tmp.join("x")).unwrap();
    let again_dir = tmp.join("x/..");
    let again = ServerPaths::for_state_dir(&again_dir).unwrap();
    for (dir, paths) in [(&tmp.path, &p), (&again_dir, &again)] {
        let in_state = dir.join("server.sock");
        // Match the production 100-byte cutoff, which leaves room below Unix socket path limits.
        if in_state.as_os_str().len() <= 100 {
            assert_eq!(paths.sockets, [in_state, fallback_path.clone()]);
        } else {
            assert_eq!(paths.sockets, [fallback_path.clone()]);
        }
    }
    assert_eq!(again.sockets.last(), p.sockets.last());
    assert_eq!(again.state_id, p.state_id);
    // Repeating the existing x/.. keeps the directory identity while pushing the lexical socket path
    // past the cutoff regardless of the temp directory's length; only the same fallback remains.
    let mut long = tmp.join("x/..");
    while long.join("server.sock").as_os_str().len() <= 100 {
        long = long.join("x/..");
    }
    let alias = ServerPaths::for_state_dir(&long).unwrap();
    assert_eq!(alias.sockets.len(), 1);
    assert_eq!(alias.sockets.last(), p.sockets.last());
    assert_eq!(alias.state_id, p.state_id);
}

#[cfg(unix)]
#[test]
fn a_long_state_dir_uses_the_fallback_alone_and_a_missing_one_has_no_paths() {
    let tmp = TempDir::new("paths-long");
    let long = tmp.join(&"d".repeat(90));
    std::fs::create_dir_all(&long).unwrap();
    let p = ServerPaths::for_state_dir(&long).unwrap();
    assert_eq!(p.sockets.len(), 1);
    assert!(p.sockets[0].starts_with(std::env::temp_dir()));
    assert_eq!(ServerPaths::for_state_dir(&tmp.join("missing")), None);
}

#[cfg(windows)]
#[test]
fn on_windows_the_one_socket_is_the_named_pipe_of_the_identity() {
    let tmp = TempDir::new("paths-pipe");
    std::fs::create_dir(tmp.join("x")).unwrap();
    // (case, spelling of the state dir)
    let rows = [
        ("plain", tmp.path.clone()),
        ("another spelling", tmp.join("x/..")),
    ];
    let first = ServerPaths::for_state_dir(&tmp.path).unwrap();
    for (case, dir) in rows {
        let p = ServerPaths::for_state_dir(&dir).unwrap();
        assert_eq!(p.sockets.len(), 1, "{case}");
        let name = p.sockets[0].to_str().unwrap();
        let hash = name.strip_prefix(r"\\.\pipe\ccting-server-").unwrap();
        assert_eq!(hash.len(), 16, "{case}");
        assert!(
            hash.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{case}"
        );
        assert_eq!(p.sockets, first.sockets, "{case}");
    }
    assert_eq!(ServerPaths::for_state_dir(&tmp.join("missing")), None);
}
