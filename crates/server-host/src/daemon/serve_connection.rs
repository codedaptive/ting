//! One connection to the machine server, from hello to close.

use super::forward_client_lines::forward_client_lines;
use super::{read_client_hello, session_for_peers, ClientPeers};
use crate::engine::Engine;
use crate::local_ipc::LocalStream;
use crate::maintenance::wall_clock_ms;
use crate::protocol::serve_lines;
use std::io::{BufReader, Cursor, Read, Write};
use std::net::Shutdown;
use std::sync::Arc;
use std::time::Duration;

/// How long a connection waits for the optional client hello before serving without one, as the fork.
const CLIENT_HELLO_TIMEOUT: Duration = Duration::from_secs(3);

pub fn serve_connection(
    stream: LocalStream,
    engine: Arc<Engine>,
    hello_line: &str,
    process_tools: Option<&str>,
    on_peers: &dyn Fn(Option<&ClientPeers>),
) -> std::io::Result<()> {
    let mut writer = stream.try_clone()?;
    writer.write_all(hello_line.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    let closer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let (peers, put_back) = read_client_hello(&mut reader, CLIENT_HELLO_TIMEOUT);
    if peers.is_some() || !put_back.is_empty() {
        engine.last_call.touch(wall_clock_ms());
    }
    on_peers(peers.as_ref());
    let (input, forwarder) = forward_client_lines(
        BufReader::new(Cursor::new(put_back).chain(reader)),
        engine.last_call.clone(),
        Arc::new(wall_clock_ms),
    );
    if let Some(launch_dir) = peers.as_ref().filter(|peer| !peer.control).and_then(|peer| peer.launch_dir.as_deref()) {
        crate::protocol::queue_open_build(&engine, launch_dir);
    }
    let session = session_for_peers(peers.as_ref(), engine, process_tools);
    let served = serve_lines(&session, input, writer);
    let _ = closer.shutdown(Shutdown::Both);
    let _ = forwarder.join();
    served
}
