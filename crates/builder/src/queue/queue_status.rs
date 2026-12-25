use std::collections::{HashMap, HashSet};

use super::{GraphKey, QueuedJob, Runner};

#[derive(Clone)]
pub(crate) struct QueueStatus {
    pub(crate) layer_jobs: usize,
    pub(crate) running: Vec<QueuedJob>,
    pub(crate) waiting: Vec<QueuedJob>,
    pub(crate) runners: HashMap<String, Runner>,
    pub(super) pending: Vec<(String, String, Option<String>, Option<String>)>,
    pub(super) asked: HashSet<String>,
    pub(super) bases: HashMap<String, String>,
    pub(super) graph_needs: HashMap<String, GraphKey>,
    pub(super) queued_at: HashMap<String, (i64, i32)>,
}
