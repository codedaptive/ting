use super::{accept_http_connections, BoundHttpPort, HttpListener, HttpSessions, HttpShared};
use crate::engine::Engine;
use ccsrv_daemon::Drain;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub(crate) fn start_http_listener_with_drain(
    bound: BoundHttpPort,
    engine: Arc<Engine>,
    process_tools: Option<String>,
    stopping: Arc<AtomicBool>,
    drain: Drain,
) -> HttpListener {
    let BoundHttpPort { listener, port } = bound;
    let connections = Arc::new(Mutex::new(HashMap::new()));
    let (accepted, loop_stopping) = (connections.clone(), stopping.clone());
    let shared = Arc::new(HttpShared {
        engine,
        process_tools,
        sessions: HttpSessions { drain, ..HttpSessions::default() },
        server_pid: std::process::id(),
    });
    HttpListener {
        port,
        connections,
        shared: shared.clone(),
        thread: Some(std::thread::spawn(move || {
            accept_http_connections(listener, shared, accepted, loop_stopping)
        })),
        stopping,
    }
}
