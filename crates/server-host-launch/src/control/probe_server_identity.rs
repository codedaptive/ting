//! Proving a server lock by its socket hello.

use ccsrv_daemon::ServerLock;
use crate::local_ipc::LocalStream;
use ccsrv_relay::read_server_hello;
use std::time::Duration;

/// Whether the socket `lock` names answers with a hello naming `lock`'s pid and version, as the fork's
/// `probeServerIdentity`: the proof that a live pid is this lock's server and not a process that reused the
/// pid; a server whose hello lacks `ccting` (a 0.1 one) proves nothing. `timeout` bounds the wait for the hello.
/// The connection is dropped after the hello.
pub fn probe_server_identity(lock: &ServerLock, timeout: Duration) -> bool {
    let Ok(mut stream) = LocalStream::connect(&lock.socket_path) else {
        return false;
    };
    read_server_hello(&server_host_proxy::daemon::TING, &mut stream, timeout)
        .is_some_and(|hello| hello.pid == lock.pid && hello.version == lock.version)
}
