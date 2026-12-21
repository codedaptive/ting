use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use super::{WorkerJob, WorkerMessage, WorkerOutcome, WorkerRequest, WorkerReservations};
use ::index::IndexProgress;

struct Reservation<'a> {
    book: &'a dyn WorkerReservations,
    id: &'a str,
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.book.release(self.id);
    }
}

fn send(writer: &mut dyn Write, request: WorkerRequest) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, &request)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

pub(super) fn drive_worker(
    job: WorkerJob,
    lines: Receiver<String>,
    writer: &mut dyn Write,
    book: &dyn WorkerReservations,
    report: &mut dyn FnMut(&IndexProgress),
    mut cancel: Option<&AtomicBool>,
) -> Option<WorkerOutcome> {
    let WorkerJob::ColdBuild { ref id, .. } = job;
    let id = id.clone();
    let _reservation = Reservation { book, id: &id };
    send(writer, WorkerRequest::Run { job }).ok()?;
    loop {
        if cancel.is_some_and(|flag| flag.load(Ordering::Acquire)) {
            send(writer, WorkerRequest::Stop).ok()?;
            cancel = None;
        }
        let line = match lines.recv_timeout(Duration::from_millis(20)) {
            Ok(line) => line,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return None,
        };
        match serde_json::from_str(&line) {
            Ok(WorkerMessage::Progress { progress }) => report(&progress.into()),
            Ok(WorkerMessage::Reserve { estimate, available }) => {
                let fits = book.fit(&id, estimate, available);
                send(writer, WorkerRequest::Fit { fits }).ok()?;
            }
            Ok(WorkerMessage::Release) => book.release(&id),
            Ok(WorkerMessage::Done { outcome }) => return Some(outcome),
            Err(_) => continue,
        }
    }
}
