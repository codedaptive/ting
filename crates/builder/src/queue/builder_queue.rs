use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use ::host_lock::fault_log::Fault;
use persistence_kit::RowStore;
use queuekit::{PersistenceKitBackend, QueueKit};

use super::builder_lease::BuilderLease;

use super::{QueueClock, QueuedJob, Runner};

pub struct BuilderQueue {
    pub(super) kit: QueueKit<PersistenceKitBackend>,
    pub(super) starts: Arc<dyn RowStore>,
    pub(super) orphans: Vec<Fault>,
    pub(super) path: PathBuf,
    pub(super) clock: Arc<dyn QueueClock>,
    pub(super) bases: HashMap<String, String>,
    pub(super) repos: HashMap<String, String>,
    pub(super) runners: HashMap<String, Runner>,
    pub(super) waiting: Vec<QueuedJob>,
    pub(super) running: Vec<QueuedJob>,
    pub(super) closed: bool,
    pub(super) unclaimed: bool,
    pub(super) last_stamp: (i64, i32),
    pub(super) _lease: BuilderLease,
    #[cfg(test)]
    pub(crate) clean_ups: usize,
    #[cfg(test)]
    pub(crate) submits: usize,
    #[cfg(test)]
    pub(crate) fail_submit_at: Option<usize>,
    #[cfg(test)]
    pub(crate) clean_up_error: Option<super::BuilderQueueError>,
}
