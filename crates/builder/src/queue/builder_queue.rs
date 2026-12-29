use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::host_lock::fault_log::Fault;
use persistence_kit::RowStore;
use queuekit::{PersistenceKitBackend, QueueKit};

use super::builder_lease::BuilderLease;

use super::{GraphKey, QueueClock, QueuedJob, Runner};

pub struct BuilderQueue {
    pub(super) kit: QueueKit<PersistenceKitBackend>,
    pub(super) starts: Arc<dyn RowStore>,
    pub(super) orphans: Vec<Fault>,
    pub(super) path: PathBuf,
    pub(super) clock: Arc<dyn QueueClock>,
    pub(super) repos: HashMap<String, String>,
    pub(super) runners: HashMap<String, Runner>,
    pub(super) layer_jobs: usize,
    pub(super) joined: HashMap<String, Vec<String>>,
    pub(super) joined_branches: HashMap<String, Vec<String>>,
    pub(super) graph_needs: HashMap<String, GraphKey>,
    pub(super) absorbed_by: HashMap<String, String>,
    pub(super) waiting: Vec<QueuedJob>,
    pub(super) running: Vec<QueuedJob>,
    pub(super) queued_at: HashMap<String, (i64, i32)>,
    pub(super) asked: HashSet<String>,
    pub(super) asking: HashMap<(String, Option<String>), usize>,
    pub(super) closed: bool,
    pub(super) unclaimed: bool,
    pub(super) last_stamp: (i64, i32),
    pub(super) _lease: BuilderLease,
    pub(crate) depth: Arc<dyn Fn(&Path) -> Option<usize> + Send + Sync>,
    #[cfg(test)]
    pub(crate) clean_ups: usize,
    #[cfg(test)]
    pub(crate) submits: usize,
    #[cfg(test)]
    pub(crate) fail_submit_at: Option<usize>,
    #[cfg(test)]
    pub(crate) clean_up_error: Option<super::BuilderQueueError>,
}
