//! Reads a connection's client lines on a thread of their own, stamping each completed read as activity.

use super::client_lines::ClientLines;
use crate::maintenance::{LastCall, MaintenanceClock};
use std::io::BufRead;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Starts a thread that reads `input` line by line, touches `last_call` with `clock()` after each nonempty read,
/// and hands the raw bytes to the returned `ClientLines`. Stamping here rather than in the session can count a line
/// while a call runs. A partial line is stamped only when its newline or EOF is read.
/// Bytes pass unchanged (including non-UTF-8), and a final line without a newline is forwarded. A read error is
/// handed on and ends the thread; so do the end of `input` and a dropped `ClientLines` on the next send.
///
/// The channel is unbounded on purpose: a bounded one would block this thread when the session falls behind, and a
/// blocked reader stops stamping. The client is a local process of the same user, so it can only queue what it sends.
pub(super) fn forward_client_lines<R: BufRead + Send + 'static>(
    input: R,
    last_call: Arc<LastCall>,
    clock: MaintenanceClock,
) -> (ClientLines, JoinHandle<()>) {
    let (sender, lines) = mpsc::channel();
    let reader = std::thread::spawn(move || forward(input, &last_call, &clock, &sender));
    let client_lines = ClientLines {
        lines,
        chunk: Vec::new(),
        consumed: 0,
    };
    (client_lines, reader)
}

/// The reader thread's loop: one `read_until` per line, stamped before it is sent to the session.
fn forward(
    mut input: impl BufRead,
    last_call: &LastCall,
    clock: &MaintenanceClock,
    lines: &Sender<std::io::Result<Vec<u8>>>,
) {
    loop {
        let mut line = Vec::new();
        match input.read_until(b'\n', &mut line) {
            Ok(0) => return,
            Ok(_) => {
                last_call.touch(clock());
                if lines.send(Ok(line)).is_err() {
                    return;
                }
            }
            Err(error) => {
                // The consumer may already be gone; the thread ends either way.
                let _ = lines.send(Err(error));
                return;
            }
        }
    }
}
