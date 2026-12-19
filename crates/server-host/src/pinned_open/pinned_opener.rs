use super::flight::Flight;
use super::PinnedOpenerDeps;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};

pub struct PinnedOpener {
    pub(super) deps: Arc<dyn PinnedOpenerDeps>,
    pub(super) stopped: AtomicBool,
    pub(super) flight: Mutex<Flight>,
    pub(super) done: Condvar,
    pub(super) last_logged: Mutex<HashMap<PathBuf, String>>,
    pub(super) failed: Mutex<HashMap<PathBuf, Option<bool>>>,
}
