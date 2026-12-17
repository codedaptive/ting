// codechi:test zut
use super::local_socket_address;
use std::path::PathBuf;

// Unix only: Windows reads `/tmp/...` as relative (it has no drive), and its server address is a pipe name.
#[cfg(unix)]
#[test]
fn an_absolute_path_or_a_unix_url_names_a_local_socket() {
    assert_eq!(
        local_socket_address("/tmp/state/server.sock"),
        Some(PathBuf::from("/tmp/state/server.sock"))
    );
    assert_eq!(
        local_socket_address("unix:/tmp/state/server.sock"),
        Some(PathBuf::from("/tmp/state/server.sock"))
    );
}

#[cfg(windows)]
#[test]
fn the_servers_pipe_name_is_accepted_unchanged() {
    assert_eq!(
        local_socket_address(r"\\.\pipe\ccting-server-0123456789abcdef"),
        Some(PathBuf::from(r"\\.\pipe\ccting-server-0123456789abcdef"))
    );
}

#[test]
fn a_network_address_or_a_relative_path_is_refused() {
    for raw in [
        "http://example.com",
        "http://example.com:4242",
        "http://127.0.0.1:4242",
        "https://localhost/",
        "tcp://10.0.0.1:4242",
        "10.0.0.1:4242",
        "localhost:4242",
        "[::1]:4242",
        "server.sock",
        "unix:server.sock",
        "unix:",
        "",
        "/tmp/a\0b",
    ] {
        assert_eq!(local_socket_address(raw), None, "{raw:?}");
    }
}
