//! Finding the running server's socket for one request.

use ccsrv_daemon::ServerPaths;
use crate::local_ipc::LocalStream;
use ccsrv_relay::read_server_hello;
use ccsrv_relay::server_candidates;
use std::time::Duration;

/// The first of `paths`' candidate sockets, in order, that connects and sends the server's hello with protocol 1
/// within `hello_timeout`, its hello already read; a socket that refuses, or sends no such hello in time, is
/// passed over. None when no candidate does.
pub(super) fn first_server_connection(paths: &ServerPaths, hello_timeout: Duration) -> Option<LocalStream> {
    server_candidates(paths).into_iter().find_map(|socket| {
        let mut stream = LocalStream::connect(&socket).ok()?;
        let hello = read_server_hello(&server_host_proxy::daemon::TING, &mut stream, hello_timeout)?;
        (hello.protocol == 1).then_some(stream)
    })
}
