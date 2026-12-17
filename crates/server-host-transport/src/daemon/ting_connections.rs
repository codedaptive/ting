//! Ting's side of every local connection to its server.

use super::forward_client_lines::forward_client_lines;
use server_host_proxy::daemon::{parse_client_hello_line, ClientPeers};
use super::session_for_peers;
use crate::engine::Engine;
use crate::local_ipc::LocalStream;
use crate::maintenance::wall_clock_ms;
use crate::protocol::serve_lines;
use ccsrv_daemon::ConnectionHandler;
use std::io::BufRead;
use std::net::Shutdown;
use std::sync::Arc;

/// Serves each connection with a session of its own over the shared engine, scoped by the client's hello
/// (`session_for_peers`); `process_tools` is this process's `CCTING_MCP_TOOLS`, for clients whose hello names none.
pub struct TingConnections {
    pub engine: Arc<Engine>,
    pub process_tools: Option<String>,
}

impl ConnectionHandler for TingConnections {
    type Peers = ClientPeers;

    fn parse_hello(&self, line: &str) -> Option<ClientPeers> {
        parse_client_hello_line(line)
    }

    /// Stamps `engine.last_call` when the client was heard, then serves its lines (`serve_lines`), each stamped
    /// as activity when read (`forward_client_lines`), so a long call counts from when its line arrived.
    fn serve(
        &self,
        peers: Option<&ClientPeers>,
        heard: bool,
        input: Box<dyn BufRead + Send>,
        output: LocalStream,
    ) -> std::io::Result<()> {
        if heard {
            self.engine.last_call.touch(wall_clock_ms());
        }
        let closer = output.try_clone()?;
        let (lines, forwarder) = forward_client_lines(input, self.engine.last_call.clone(), Arc::new(wall_clock_ms));
        let session = session_for_peers(peers, self.engine.clone(), self.process_tools.as_deref());
        let served = serve_lines(&session, lines, output);
        let _ = closer.shutdown(Shutdown::Both);
        let _ = forwarder.join();
        served
    }
}
