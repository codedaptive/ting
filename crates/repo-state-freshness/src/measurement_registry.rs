//! Pending roots and live threads have different lifetimes: settling removes only the pending key.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use super::measurement_pending::MeasurementPending;

pub(super) struct MeasurementRegistry {
    pub(super) state: Mutex<RegistryState>,
    pub(super) ending: Mutex<()>,
    /// Counts admissions that found `state` held at their first attempt and then waited for it, so tests can prove
    /// a caller met the held lock rather than only arriving near it.
    #[cfg(any(debug_assertions, feature = "test-support"))]
    pub(super) contended: std::sync::atomic::AtomicUsize,
}

pub(super) struct RegistryState {
    pub(super) pending: Vec<(PathBuf, Arc<MeasurementPending>)>,
    pub(super) live: Vec<(Arc<MeasurementPending>, Option<JoinHandle<()>>)>,
    pub(super) ending: bool,
}

impl MeasurementRegistry {
    pub(super) const fn new() -> Self {
        Self {
            state: Mutex::new(RegistryState {
                pending: Vec::new(),
                live: Vec::new(),
                ending: false,
            }),
            ending: Mutex::new(()),
            #[cfg(any(debug_assertions, feature = "test-support"))]
            contended: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}
