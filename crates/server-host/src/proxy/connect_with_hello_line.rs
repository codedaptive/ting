//! One attempt to reach the machine server at one socket, with a hello already serialized.

use super::{read_server_hello, ServerConnect};
use crate::daemon::is_older_release;
use crate::local_ipc::LocalStream;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// Connects to `socket`, checks the server's hello names exactly `version`, and sends `hello_line` (one JSON
/// object, written as one line) before anything else. An older release is `OlderVersion`, any other version
/// `OtherVersion`; neither is sent the hello. A hello without `ccting` (a 0.1 server's says `codegraph`) is not
/// one: that server is `Unreachable`, never `OlderVersion` (spec rule 0). `hello_timeout` bounds the wait for the
/// server's hello. Prints nothing: the caller says what an outcome means for its user.
pub fn connect_with_hello_line(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    let Ok(stream) = LocalStream::connect(socket) else {
        return ServerConnect::Unreachable;
    };
    exchange_hello(stream, version, hello_timeout, hello_line)
}

/// The launcher checks the connect error separately. Only a missing or refused socket permits a start.
pub(super) fn exchange_hello(
    mut stream: LocalStream,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    let Some(server) = read_server_hello(&mut stream, hello_timeout) else {
        return ServerConnect::Unreachable;
    };
    if server.ccting != version && is_older_release(&server.ccting, version) {
        return ServerConnect::OlderVersion(server.ccting);
    }
    if server.ccting != version {
        return ServerConnect::OtherVersion(server.ccting);
    }
    // A failed write is harmless: the server serves the session without a hello (and so without an anchor),
    // and the close that follows such a failure ends the caller's exchange anyway.
    let _ = writeln!(stream, "{hello_line}");
    ServerConnect::Connected(stream)
}
