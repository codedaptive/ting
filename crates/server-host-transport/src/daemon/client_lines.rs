//! The session's view of a connection's client lines, fed by `forward_client_lines`.

use std::sync::mpsc::Receiver;

/// A `BufRead` over the lines the reader thread forwards: each received chunk is the buffer until it is consumed,
/// a forwarded read error is returned as the error, and a closed channel is the end of input.
pub(super) struct ClientLines {
    pub(super) lines: Receiver<std::io::Result<Vec<u8>>>,
    /// The line being handed out.
    pub(super) chunk: Vec<u8>,
    /// How many bytes of `chunk` the session has consumed.
    pub(super) consumed: usize,
}
