use super::{read_server_hello, ServerConnect};
use crate::daemon::{is_older_release, TING};
use crate::local_ipc::LocalStream;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

pub fn connect_with_hello_line(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    ccsrv_relay::connect_with_hello_line(&TING, socket, version, hello_timeout, hello_line)
}

pub(super) fn exchange_hello(
    mut stream: LocalStream,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    let Some(server) = read_server_hello(&mut stream, hello_timeout) else {
        return ServerConnect::Unreachable;
    };
    if server.ccting == version {
        let _ = writeln!(stream, "{hello_line}");
        return ServerConnect::Connected(stream);
    }
    if is_older_release(&server.ccting, version) {
        return ServerConnect::OlderVersion(server.ccting);
    }
    ServerConnect::OtherVersion(server.ccting)
}
