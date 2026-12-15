//! A shutdown watcher_policy that does not move the stop off its calling thread.

use std::sync::mpsc;
use std::time::Duration;

/// Runs `stop` on the calling thread while a watcher_policy waits up to `limit` for its completion message.
/// On timeout the watcher_policy runs `on_overrun` once; receiving the message or a disconnected channel skips it.
/// The wait starts when the watcher_policy runs, and completion near the deadline can race with timeout.
/// If `stop` returns normally, joins the watcher_policy before returning; a panic in `stop` unwinds without joining.
pub fn stop_within(
    limit: Duration,
    stop: impl FnOnce(),
    on_overrun: impl FnOnce() + Send + 'static,
) {
    let (finished, completion) = mpsc::channel();
    let watcher_policy = std::thread::spawn(move || {
        if matches!(
            completion.recv_timeout(limit),
            Err(mpsc::RecvTimeoutError::Timeout)
        ) {
            on_overrun();
        }
    });
    stop();
    let _ = finished.send(());
    let _ = watcher_policy.join();
}
