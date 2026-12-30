//! `watch_stop_signal`: send a stop source into the builder's process-event channel.

use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use super::process_event::ProcessEvent;

/// Bound signal latency without busy waiting; cancellation wakes the thread immediately.
const POLL: Duration = Duration::from_millis(50);

struct Watch {
    cancel: Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.cancel.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Polls `source` until it reports a signal, sends one `Signalled`, and ends. Dropping the returned guard cancels
/// and joins the watcher, so an injected source is no longer polled after its builder run returns.
pub(super) fn watch_stop_signal(
    source: Arc<dyn Fn() -> bool + Send + Sync>,
    events: Sender<ProcessEvent>,
) -> std::io::Result<impl Drop> {
    let (cancel, cancelled) = mpsc::channel();
    let thread = std::thread::Builder::new().name("ting-builder-signal".into()).spawn(move || loop {
        if source() {
            let _ = events.send(ProcessEvent::Signalled);
            return;
        }
        if cancelled.recv_timeout(POLL) != Err(mpsc::RecvTimeoutError::Timeout) {
            return;
        }
    })?;
    Ok(Watch { cancel, thread: Some(thread) })
}
