use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};

pub(super) static RECEIVED: AtomicI32 = AtomicI32::new(0);
pub(super) static REPEATED: AtomicI32 = AtomicI32::new(0);
pub(super) static WAITED: AtomicBool = AtomicBool::new(false);

pub(super) fn install_handlers() {
    let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: `on_signal` uses only async-signal-safe atomic operations.
    unsafe {
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
}

pub(super) fn restore_defaults() {
    // SAFETY: SIG_DFL is a valid disposition for both stop signals.
    unsafe {
        libc::signal(libc::SIGTERM, libc::SIG_DFL);
        libc::signal(libc::SIGINT, libc::SIG_DFL);
    }
}

pub(super) fn raise(signal: libc::c_int) {
    // SAFETY: the caller intentionally sends SIGTERM or SIGINT to this process.
    unsafe { libc::raise(signal) };
}

extern "C" fn on_signal(signal: libc::c_int) {
    let waited = WAITED.load(SeqCst);
    if RECEIVED.compare_exchange(0, signal, SeqCst, SeqCst).is_err() || waited {
        REPEATED.store(signal, SeqCst);
    }
}
