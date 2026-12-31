#[cfg(unix)]
pub fn repeated_stop_signal() -> bool {
    super::stop_signal_handler::REPEATED.load(std::sync::atomic::Ordering::SeqCst) != 0
}

#[cfg(not(unix))]
pub fn repeated_stop_signal() -> bool {
    false
}
