#[cfg(unix)]
use super::stop_signal_handler::{RECEIVED, WAITED};
#[cfg(unix)]
use std::sync::atomic::Ordering::SeqCst;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(50);

#[cfg(unix)]
pub fn wait_for_stop_signal(requested: &dyn Fn() -> Option<&'static str>) -> &'static str {
    let reason = loop {
        match RECEIVED.load(SeqCst) {
            libc::SIGTERM => break "SIGTERM",
            libc::SIGINT => break "SIGINT",
            _ => {}
        }
        if let Some(reason) = requested() {
            break reason;
        }
        std::thread::sleep(POLL);
    };
    WAITED.store(true, SeqCst);
    reason
}

#[cfg(not(unix))]
pub fn wait_for_stop_signal(requested: &dyn Fn() -> Option<&'static str>) -> &'static str {
    loop {
        if let Some(reason) = requested() {
            return reason;
        }
        std::thread::sleep(POLL);
    }
}
