use super::HttpShared;
use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub fn accept_http_connections(
    listener: Arc<TcpListener>,
    shared: Arc<HttpShared>,
    connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    stopping: Arc<AtomicBool>,
) {
    let Ok(listener) = Arc::try_unwrap(listener).or_else(|held| held.try_clone()) else {
        return;
    };
    ccsrv_mcp::accept_http_connections(listener, shared.transport().clone(), connections, stopping);
}
