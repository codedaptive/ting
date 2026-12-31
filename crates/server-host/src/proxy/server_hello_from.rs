use crate::daemon::ServerHello;

impl From<ccsrv_daemon::ServerHello> for ServerHello {
    fn from(hello: ccsrv_daemon::ServerHello) -> Self {
        Self {
            ccting: hello.version,
            pid: hello.pid,
            socket_path: hello.socket_path,
            protocol: hello.protocol,
        }
    }
}
