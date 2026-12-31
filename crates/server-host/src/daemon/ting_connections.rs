use super::forward_client_lines::forward_client_lines;
use super::{parse_client_hello_line, session_for_peers, ClientPeers};
use crate::engine::Engine;
use crate::local_ipc::LocalStream;
use crate::maintenance::wall_clock_ms;
use crate::protocol::serve_lines_with_drain;
use ccsrv_daemon::{ConnectionHandler, Drain};
use std::io::BufRead;
use std::net::Shutdown;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

pub(super) struct TingConnections {
    pub(super) engine: Arc<Engine>,
    pub(super) process_tools: Option<String>,
    pub(super) drain: Drain,
    pub(super) stop_requested: Option<AtomicBool>,
    pub(super) activity: Arc<AtomicU64>,
}

impl ConnectionHandler for TingConnections {
    type Peers = ClientPeers;

    fn parse_hello(&self, line: &str) -> Option<ClientPeers> {
        parse_client_hello_line(line)
    }

    fn serve(
        &self,
        peers: Option<&ClientPeers>,
        heard: bool,
        input: Box<dyn BufRead + Send>,
        output: LocalStream,
    ) -> std::io::Result<()> {
        self.activity.fetch_add(1, Ordering::SeqCst);
        if heard {
            self.engine.last_call.touch(wall_clock_ms());
        }
        let reader = output.try_clone()?;
        let (lines, forwarder) =
            forward_client_lines(input, self.engine.last_call.clone(), Arc::new(wall_clock_ms));
        let session = session_for_peers(peers, self.engine.clone(), self.process_tools.as_deref());
        let served = serve_lines_with_drain(
            &session,
            lines,
            output,
            self.drain.clone(),
            self.stop_requested.as_ref(),
        );
        let _ = reader.shutdown(Shutdown::Read);
        let _ = forwarder.join();
        self.activity.fetch_add(1, Ordering::SeqCst);
        served
    }
}
