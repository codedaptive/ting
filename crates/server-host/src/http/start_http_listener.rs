use super::{start_http_listener_with_drain, BoundHttpPort, HttpListener};
use crate::engine::Engine;
use ccsrv_daemon::Drain;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub fn start_http_listener(
    bound: BoundHttpPort,
    engine: Arc<Engine>,
    process_tools: Option<String>,
    stopping: Arc<AtomicBool>,
) -> HttpListener {
    start_http_listener_with_drain(bound, engine, process_tools, stopping, Drain::new())
}
