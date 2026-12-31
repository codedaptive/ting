#[cfg(unix)]
pub fn end_by_repeated_stop_signal() {
    use super::stop_signal_handler::{raise, restore_defaults, REPEATED};

    restore_defaults();
    raise(match REPEATED.load(std::sync::atomic::Ordering::SeqCst) {
        0 => libc::SIGTERM,
        signal => signal,
    });
    std::process::exit(0);
}

#[cfg(not(unix))]
pub fn end_by_repeated_stop_signal() {
    std::process::exit(0);
}
