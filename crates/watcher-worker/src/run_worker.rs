//! `run_worker`: the watcher thread's loop.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Instant;

use super::WatchState;
use super::worker_message::WorkerMessage;

/// Waits for the next message or the next deadline, whichever is first, and runs what is due, until a stop, a
/// degrade, or every sender gone. Events are waited on, never polled. Marks the watcher not running on exit; the
/// state (and with it the OS watch) is dropped here.
pub fn run_worker(mut state: WatchState, messages: Receiver<WorkerMessage>) {
    while !state.is_stopped() {
        let message = match state.next_deadline() {
            Some(at) => messages.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => messages.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match message {
            Ok(WorkerMessage::Event(event)) => state.handle_event(event, Instant::now()),
            Ok(WorkerMessage::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
        state.tick(Instant::now());
    }
    state.worker_exited();
}
