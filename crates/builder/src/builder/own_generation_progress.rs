use std::sync::atomic::AtomicBool;
#[cfg(any(test, feature = "test-support"))]
use std::sync::atomic::Ordering;

use super::service_shared::ServiceShared;
use ::index::IndexProgress;

#[cfg(any(test, feature = "test-support"))]
pub(super) fn own_generation_progress<'a>(
    shared: &ServiceShared,
    generation: u64,
    cancel: Option<&'a AtomicBool>,
) -> impl FnMut(&IndexProgress) + 'a {
    let mut hook = shared.own_generation_build.lock().unwrap_or_else(|e| e.into_inner()).clone();
    move |_: &IndexProgress| {
        let stops = hook.take().is_some_and(|hook| hook(generation));
        if let Some(cancel) = cancel.filter(|_| stops) {
            cancel.store(true, Ordering::SeqCst);
        }
    }
}

#[cfg(not(any(test, feature = "test-support")))]
pub(super) fn own_generation_progress(
    _: &ServiceShared,
    _: u64,
    _: Option<&AtomicBool>,
) -> impl FnMut(&IndexProgress) {
    |_: &IndexProgress| {}
}
