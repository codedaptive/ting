use super::ting_connections::TingConnections;
use super::ClientPeers;
use crate::engine::Engine;
use crate::local_ipc::LocalStream;
use ccsrv_daemon::Drain;
use std::sync::Arc;

pub fn serve_connection(
    stream: LocalStream,
    engine: Arc<Engine>,
    hello_line: &str,
    process_tools: Option<&str>,
    on_peers: &dyn Fn(Option<&ClientPeers>),
) -> std::io::Result<()> {
    let handler = TingConnections {
        engine,
        process_tools: process_tools.map(str::to_owned),
        drain: Drain::new(),
        stop_requested: None,
        activity: Arc::default(),
    };
    ccsrv_daemon::serve_connection(stream, &handler, hello_line, on_peers, false)
}
