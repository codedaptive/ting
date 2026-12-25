use std::collections::{HashMap, HashSet};
use std::sync::{atomic::AtomicBool, Arc};
use std::thread::JoinHandle;

use super::hold::Hold;
use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::maintenance::StepOutcome;
use crate::{BuilderQueue, JobKind, Runner};
use ::index::IndexResult;

pub(super) struct ServiceState {
    pub(super) queue: BuilderQueue,
    pub(super) job_clocks: HashMap<String, super::job_clock::JobClock>,
    pub(super) deadline_exit: Option<String>,
    pub(super) cancellations: HashMap<String, Arc<AtomicBool>>,
    pub(super) holds: HashMap<HoldKey, Hold>,
    pub(super) store_users: HashMap<HoldKey, Vec<&'static str>>,
    pub(super) sync_waiters: HashMap<HoldKey, usize>,
    pub(super) layer_failures: HashMap<HoldKey, String>,
    pub(super) dropping: HashSet<HoldKey>,
    pub(super) gone_roots: HashSet<String>,
    pub(super) base_moving: HashSet<HoldKey>,
    pub(super) base_requests: HashMap<HoldKey, HoldKey>,
    pub(super) layer_builds_owed: HashSet<HoldKey>,
    pub(super) building: HashSet<HoldKey>,
    pub(super) removing: HashSet<HoldKey>,
    pub(super) failed_builds: HashSet<HoldKey>,
    pub(super) plain_cold_builds: HashSet<HoldKey>,
    pub(super) rebuild_jobs: HashSet<String>,
    pub(super) seed_fallbacks: HashSet<String>,
    pub(super) explicit_builds: HashSet<HoldKey>,
    pub(super) job_starts: HashMap<String, super::job_start::JobStart>,
    pub(super) builds: HashMap<String, IndexResult>,
    pub(super) queue_places: HashMap<String, u32>,
    pub(super) progress_requests: HashMap<String, Vec<u64>>,
    pub(super) waiters: HashMap<String, usize>,
    pub(super) outcomes: HashMap<String, JobOutcome>,
    pub(super) retries: HashMap<String, String>,
    pub(super) maintenance: HashMap<String, StepOutcome>,
    pub(super) next_generation: u64,
    pub(super) stopping: bool,
    pub(super) stopped: bool,
    pub(super) live_runners: HashSet<Runner>,
    pub(super) runner_threads: Vec<JoinHandle<()>>,
    #[cfg(test)]
    pub(super) runners_joined: usize,
    pub(super) runners_left: usize,
    pub(super) runner_done: bool,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) teardown_done: bool,
}

impl ServiceState {
    pub(super) fn new(queue: BuilderQueue) -> ServiceState {
        let left = queue.state();
        let building = left
            .running
            .iter()
            .chain(&left.waiting)
            .filter(|job| job.kind.is_cold() || job.kind == JobKind::Seed)
            .map(|job| HoldKey { root: job.root.clone(), folder: job.folder.clone() })
            .collect();
        ServiceState {
            queue,
            job_clocks: HashMap::new(),
            deadline_exit: None,
            cancellations: HashMap::new(),
            holds: HashMap::new(),
            store_users: HashMap::new(),
            sync_waiters: HashMap::new(),
            layer_failures: HashMap::new(),
            dropping: HashSet::new(),
            gone_roots: HashSet::new(),
            base_moving: HashSet::new(),
            base_requests: HashMap::new(),
            layer_builds_owed: HashSet::new(),
            building,
            removing: HashSet::new(),
            failed_builds: HashSet::new(),
            plain_cold_builds: HashSet::new(),
            rebuild_jobs: HashSet::new(),
            seed_fallbacks: HashSet::new(),
            explicit_builds: HashSet::new(),
            job_starts: HashMap::new(),
            builds: HashMap::new(),
            queue_places: HashMap::new(),
            progress_requests: HashMap::new(),
            waiters: HashMap::new(),
            outcomes: HashMap::new(),
            retries: HashMap::new(),
            maintenance: HashMap::new(),
            next_generation: 1,
            stopping: false,
            stopped: false,
            live_runners: HashSet::new(),
            runner_threads: Vec::new(),
            #[cfg(test)]
            runners_joined: 0,
            runners_left: 1,
            runner_done: false,
            #[cfg(any(test, feature = "test-support"))]
            teardown_done: false,
        }
    }

    pub(super) fn queued_sync(&self, key: &HoldKey) -> Option<&str> {
        self.queue
            .find_queued(|job| job.kind == JobKind::Sync && job.root == key.root && job.folder == key.folder)
            .map(|job| job.id.as_str())
    }

    pub(super) fn cancelled(&self, id: &str) -> bool {
        ::shared::stop_requested(self.cancellations.get(id).map(AsRef::as_ref))
    }

    pub(super) fn hold_mut(&mut self, key: &HoldKey, generation: u64) -> Option<&mut Hold> {
        self.holds.get_mut(key).filter(|hold| hold.generation == generation)
    }

    pub(super) fn is_live(&self, key: &HoldKey, generation: u64) -> bool {
        !self.stopping
            && self
                .holds
                .get(key)
                .is_some_and(|hold| hold.generation == generation && !hold.closed && hold.owner)
    }
}
