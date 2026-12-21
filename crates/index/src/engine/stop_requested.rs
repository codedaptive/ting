use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn stop_requested(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
}
