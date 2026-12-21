use ::builder::{WorkerMessage, WorkerReservations};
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

impl<W: Write + Send> WorkerReservations for PipeReservations<W> {
    fn fit(&self, _: &str, estimate: u64, available: u64) -> bool {
        let answers = self.answers.lock().unwrap_or_else(|e| e.into_inner());
        self.send(WorkerMessage::Reserve { estimate, available }).is_ok()
            && answers.recv().unwrap_or(false)
    }

    fn release(&self, _: &str) {
        let _ = self.send(WorkerMessage::Release);
    }
}
