use crate::install_stop_signals::install_stop_signals;
use crate::pipes::ProcessEvent;
use std::sync::mpsc::Sender;
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use std::time::Duration;

/// Watches `stop_signal`, or the process's SIGTERM and SIGINT when it is `None` (`install_stop_signals`), sending
/// one `Signalled` into `events` when it fires. Returns the watcher's guard, the handlers' guard, and the polled
/// source itself, so a caller can read a signal the watcher has not polled yet. The tuple drops the watcher first,
/// and the handlers stay installed until the run returns. `Err` is the line to log when the handlers cannot be
/// installed or the watcher cannot start.
pub(crate) fn listen_for_stop(
    stop_signal: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    events: Sender<ProcessEvent>,
) -> Result<(impl Drop, Option<impl Drop>, Arc<dyn Fn() -> bool + Send + Sync>), String> {
    let (handlers, source) = match stop_signal {
        Some(source) => (None, source),
        None => {
            let (handlers, source) = install_stop_signals();
            let handlers = handlers.map_err(|e| format!("cannot install the builder's stop signal handlers: {e}"))?;
            (Some(handlers), source)
        }
    };
    let watch = watch_stop_signal(source.clone(), events)
        .map_err(|e| format!("cannot watch for the builder's stop signal: {e}"))?;
    Ok((watch, handlers, source))
}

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
pub(crate) fn watch_stop_signal(
    source: Arc<dyn Fn() -> bool + Send + Sync>,
    events: Sender<ProcessEvent>,
) -> std::io::Result<impl Drop> {
    let (cancel, cancelled) = mpsc::channel();
    let thread = std::thread::Builder::new().name("tessera-builder-signal".into()).spawn(move || loop {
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
