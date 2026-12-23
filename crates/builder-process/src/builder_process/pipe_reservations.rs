use ::builder::WorkerMessage;
use std::io::{self, Write};
use std::sync::{mpsc::Receiver, Mutex};

pub(super) struct PipeReservations<W> {
    pub(super) output: Mutex<W>,
    pub(super) answers: Mutex<Receiver<bool>>,
}

impl<W: Write> PipeReservations<W> {
    pub(super) fn send(&self, message: WorkerMessage) -> io::Result<()> {
        let mut output = self.output.lock().unwrap_or_else(|e| e.into_inner());
        writeln!(output, "{}", serde_json::to_string(&message)?)?;
        output.flush()
    }
}
