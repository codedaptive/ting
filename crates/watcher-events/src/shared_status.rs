//! `SharedStatus`: what the watcher's thread tells its handle.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use ::source_model::ScopeIgnore;

/// Written by the worker thread, read by `FileWatcher`.
#[derive(Default)]
pub struct SharedStatus {
    /// True from a successful start until the worker thread exits.
    pub running: AtomicBool,
    /// The degrade reason once watching has degraded; kept after the worker exits, so `degraded_reason` still says.
    pub degraded: Mutex<Option<String>>,
    /// The scope matcher the watcher filters by now, replaced each time a scope file rebuilds it.
    pub scope: Mutex<Option<Arc<ScopeIgnore>>>,
}
