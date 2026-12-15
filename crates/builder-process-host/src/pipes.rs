use builder_protocol::BuilderToServer;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// The service's sends written to `output`, one JSON line each (`BuilderToServer::to_line`), flushed at once so the
/// server reads every message when it is sent. The lock keeps lines from the service's threads whole. A write that
/// fails is the server gone (the fork's failed `send`): it sends `Closed` to `events` once, and every later message is
/// dropped unwritten.
pub(crate) fn line_sender<W: Write + Send + 'static>(
    output: W,
    events: Sender<ProcessEvent>,
) -> Arc<dyn Fn(&BuilderToServer) + Send + Sync> {
    let output = Mutex::new(output);
    let events = Mutex::new(events);
    let broken = AtomicBool::new(false);
    Arc::new(move |message: &BuilderToServer| {
        if broken.load(Ordering::SeqCst) {
            return;
        }
        let mut output = output.lock().unwrap_or_else(|e| e.into_inner());
        let written = output.write_all(message.to_line().as_bytes()).and_then(|()| output.flush());
        if written.is_err() && !broken.swap(true, Ordering::SeqCst) {
            let _ = events.lock().unwrap_or_else(|e| e.into_inner()).send(ProcessEvent::Closed);
        }
    })
}

/// Reads `input` to its end, sending each line (its newline dropped, bytes that are not UTF-8 replaced) as a
/// `Line`, then one `Closed` when the input ends or a read fails. A last line without a newline is still a line.
/// Returns early, sending nothing more, once the receiver is gone.
pub(crate) fn read_lines<R: Read>(input: R, events: &Sender<ProcessEvent>) {
    let mut reader = BufReader::new(input);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if buffer.last() == Some(&b'\n') {
                    buffer.pop();
                }
                let line = String::from_utf8_lossy(&buffer).into_owned();
                if events.send(ProcessEvent::Line(line)).is_err() {
                    return;
                }
            }
        }
    }
    let _ = events.send(ProcessEvent::Closed);
}

/// A stdin request, a closed server pipe (EOF, read failure or failed send), or the process's stop signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProcessEvent {
    Line(String),
    Closed,
    Signalled,
}
