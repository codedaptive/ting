use super::stop_within;
use std::sync::mpsc;
use std::time::Duration;

const SIGNAL_POLL_INTERVAL: Duration = Duration::from_millis(50);

pub fn shut_down_within(
    limit: Duration,
    stop: impl FnOnce(),
    repeated: impl Fn() -> bool + Send + 'static,
    on_overrun: impl FnOnce() + Send + 'static,
    on_repeat: impl FnOnce() + Send + 'static,
) {
    let (finished, completion) = mpsc::channel::<()>();
    let watcher = std::thread::spawn(move || {
        while completion.try_recv() == Err(mpsc::TryRecvError::Empty) {
            if repeated() {
                on_repeat();
                return;
            }
            if completion.recv_timeout(SIGNAL_POLL_INTERVAL) != Err(mpsc::RecvTimeoutError::Timeout) {
                return;
            }
        }
    });
    stop_within(limit, stop, on_overrun);
    drop(finished);
    let _ = watcher.join();
}
