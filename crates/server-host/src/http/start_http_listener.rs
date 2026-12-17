//! Starting the machine server's HTTP listener.

use super::{accept_http_connections, BoundHttpPort, HttpListener, HttpSessions, HttpShared};
use crate::engine::Engine;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// Starts accepting MCP requests only after the server has its socket and engine ready.
pub fn start_http_listener(
    bound: BoundHttpPort,
    engine: Arc<Engine>,
    process_tools: Option<String>,
    stopping: Arc<AtomicBool>,
) -> HttpListener {
    let BoundHttpPort { listener, port } = bound;
    let connections = Arc::new(Mutex::new(HashMap::new()));
    let (accepted, loop_stopping) = (connections.clone(), stopping.clone());
    HttpListener {
        port,
        connections,
        thread: Some(std::thread::spawn(move || {
            accept_http_connections(
                listener,
                Arc::new(HttpShared {
                    engine,
                    process_tools,
                    sessions: HttpSessions::default(),
                    server_pid: std::process::id(),
                }),
                accepted,
                loop_stopping,
            )
        })),
        stopping,
    }
}
