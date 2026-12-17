//! The machine server holds this port from before socket setup through builder shutdown.

use super::{read_http_port, record_http_port};
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::Arc;

/// A clone shares the same listener. No second bind between winning the port and serving HTTP.
#[derive(Clone, Debug)]
pub struct BoundHttpPort {
    pub(super) listener: Arc<TcpListener>,
    pub(super) port: u16,
}

/// The listener on the recorded port and that port. With no record, the listener is bound before its port is
/// recorded and is never released in between, since a released port can be taken by another socket while
/// clients already connect to it. Err is the reason to log.
pub fn bind_http_port(port_file: &Path) -> Result<BoundHttpPort, String> {
    let no_port = |e: io::Error| format!("no port from {} ({e})", port_file.display());
    let listen = |port: u16| {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .map(|listener| BoundHttpPort { listener: Arc::new(listener), port })
            .map_err(|e| format!("cannot bind port {port} on 127.0.0.1 ({e})"))
    };
    if let Some(port) = read_http_port(port_file).map_err(no_port)? {
        return listen(port);
    }
    let mut fresh = listen(0)?;
    let bound = fresh.listener.local_addr().map_err(no_port)?.port();
    let recorded = record_http_port(port_file, bound).map_err(no_port)?;
    if recorded == bound {
        fresh.port = bound;
        return Ok(fresh);
    }
    // Another writer's record won: its port is the one clients use.
    drop(fresh);
    listen(recorded)
}
