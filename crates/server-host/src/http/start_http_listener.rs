use super::{accept_http_connections, read_http_port, record_http_port, HttpListener, HttpSessions, HttpShared};
use crate::engine::Engine;
use std::collections::HashMap;
use std::io::{self, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

pub fn start_http_listener(
    port_file: &Path,
    engine: Arc<Engine>,
    process_tools: Option<String>,
    stopping: Arc<AtomicBool>,
    activity: Arc<AtomicU64>,
    log: &mut dyn Write,
) -> Option<HttpListener> {
    let (listener, port) = match listen_on_recorded_port(port_file) {
        Ok(bound) => bound,
        Err(reason) => {
            let _ = writeln!(log, "MCP over HTTP is off: {reason}; sessions use the socket.");
            return None;
        }
    };
    let connections = Arc::new(Mutex::new(HashMap::new()));
    let (accepted, loop_stopping) = (connections.clone(), stopping.clone());
    let shared = Arc::new(HttpShared {
        engine,
        process_tools,
        sessions: HttpSessions::counting(activity),
        server_pid: std::process::id(),
    });
    Some(HttpListener {
        port,
        connections,
        shared: shared.clone(),
        thread: Some(std::thread::spawn(move || {
            accept_http_connections(listener, shared, accepted, loop_stopping)
        })),
        stopping,
    })
}

fn listen_on_recorded_port(port_file: &Path) -> Result<(TcpListener, u16), String> {
    let no_port = |e: io::Error| format!("no port from {} ({e})", port_file.display());
    let listen = |port: u16| {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .map(|listener| (listener, port))
            .map_err(|e| format!("cannot listen on 127.0.0.1:{port} ({e})"))
    };
    if let Some(port) = read_http_port(port_file).map_err(no_port)? {
        return listen(port);
    }
    let (fresh, _) = listen(0)?;
    let bound = fresh.local_addr().map_err(no_port)?.port();
    let recorded = record_http_port(port_file, bound).map_err(no_port)?;
    if recorded == bound {
        return Ok((fresh, bound));
    }
    drop(fresh);
    listen(recorded)
}
