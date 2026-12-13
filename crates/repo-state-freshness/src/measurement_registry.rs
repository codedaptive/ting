//! Pending roots and live threads have different lifetimes: settling removes only the pending key.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use super::measurement_pending::MeasurementPending;

pub(super) struct MeasurementRegistry {
    pub(super) state: Mutex<RegistryState>,
    pub(super) ending: Mutex<()>,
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
        }
    }
}
