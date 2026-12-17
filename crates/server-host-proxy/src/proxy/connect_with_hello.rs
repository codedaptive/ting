//! One attempt to reach the machine server at one socket.

use ccsrv_relay::{connect_with_hello_line, ServerConnect};
use crate::daemon::ClientHello;
use std::path::Path;
use std::time::Duration;

/// Connects to `socket`, checks the server's hello names exactly `version`, and sends `hello` (the client
/// hello: pids, launch directory, focus, raw allowlist) before anything else, as the fork's
/// `connectWithHello` (`connect_with_hello_line` with `hello` serialized). A session is never piped through a
/// server of another version: an older release is `OlderVersion`, any other is `OtherVersion`, returned for
/// the caller to act on (`reach_server` replaces an older one through its `replace_older`; this function does
/// not); a 0.1 server, whose hello has no `ccting` key, is `Unreachable`. This function writes nothing.
/// `hello_timeout` bounds the wait for the server's hello.
pub fn connect_with_hello(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello: &ClientHello,
) -> ServerConnect {
    let line = serde_json::to_string(hello).unwrap_or_default();
    connect_with_hello_line(&crate::daemon::TING, socket, version, hello_timeout, &super::client_settings(&line))
}
