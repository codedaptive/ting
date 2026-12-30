use crate::daemon::{ServerHello, TING};
use crate::local_ipc::LocalStream;
use std::time::Duration;

pub fn read_server_hello(stream: &mut LocalStream, timeout: Duration) -> Option<ServerHello> {
    ccsrv_relay::read_server_hello(&TING, stream, timeout).map(|hello| ServerHello {
        ccting: hello.version,
        pid: hello.pid,
        socket_path: hello.socket_path,
        protocol: hello.protocol,
    })
}
