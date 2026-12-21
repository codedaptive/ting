use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::hold_key::HoldKey;
use crate::queue::QueueStatus;

pub(super) struct StatusView {
    pub(super) queue: QueueStatus,
    pub(super) cancellations: HashMap<String, Arc<AtomicBool>>,
    pub(super) failures: HashMap<HoldKey, String>,
    pub(super) waits: HashMap<HoldKey, String>,
    pub(super) owed: HashSet<HoldKey>,
    pub(super) rebuild_jobs: HashSet<String>,
}
