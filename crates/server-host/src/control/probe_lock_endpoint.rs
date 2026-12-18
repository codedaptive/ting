use super::EndpointProbe;
use crate::daemon::ServerLock;
use crate::local_ipc::LocalStream;
use crate::proxy::read_server_hello;
use std::io::ErrorKind;
use std::time::Duration;

pub fn probe_lock_endpoint(lock: &ServerLock, timeout: Duration) -> EndpointProbe {
    let mut stream = match LocalStream::connect(&lock.socket_path) {
        Ok(stream) => stream,
        Err(e) => match e.kind() {
            ErrorKind::ConnectionRefused | ErrorKind::NotFound => return EndpointProbe::Free,
            _ => return EndpointProbe::Silent,
        },
    };
    match read_server_hello(&mut stream, timeout) {
        Some(hello) if hello.pid == lock.pid && hello.ccting == lock.version => EndpointProbe::Proven,
        _ => EndpointProbe::Silent,
    }
}
