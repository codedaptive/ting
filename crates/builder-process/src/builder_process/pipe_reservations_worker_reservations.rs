use super::pipe_reservations::PipeReservations;
use ::builder::{WorkerMessage, WorkerReservations};
use std::io::Write;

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
