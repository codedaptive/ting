use std::sync::atomic::{AtomicBool, Ordering};

pub fn stop_requested(stop: Option<&AtomicBool>) -> bool {
    stop.is_some_and(|flag| flag.load(Ordering::SeqCst))
}
