use crate::hold::{Hold, HoldKey};
use crate::wait::JobOutcome;
use builder_protocol::StepOutcome;
use builder_queue::{BuilderQueue, JobKind};
use index_types::IndexResult;
use std::collections::{HashMap, HashSet};

/// The queue, the holds by root and folder (`HoldKey`: one root's indexes under two folder names are two holds), the
/// root and folder pairs whose seed or cold build is queued or running (the fork's `BuilderSeedHost.cold`) or whose
/// abandoned index is being discarded, those whose build failed in this builder (not built again until it restarts),
/// the explicit builds whose job skips admission, the finished jobs and build results someone waits on, the requests
/// each explicit build's progress is pushed to, and the retry each failed job's waiters follow.
pub struct ServiceState {
    pub queue: BuilderQueue,
    pub holds: HashMap<HoldKey, Hold>,
    pub building: HashSet<HoldKey>,
    pub failed_builds: HashSet<HoldKey>,
    /// The keys of cold builds queued for a plain directory (no git at or above the root when queued), taken out by
    /// the job's start under the key it was queued with (`cold_build_job`). In memory only, so a job queued by an
    /// earlier builder is re-checked as not plain.
    pub plain_cold_builds: HashSet<HoldKey>,
    /// The keys of cold builds an explicit `init` or `index` queued (`await_explicit_build`), whose job takes the key
    /// out at its start and skips the admission: the builder takes any root it is asked for (spec rule 40). In
    /// memory only, so a job queued by an earlier builder runs the admission.
    pub explicit_builds: HashSet<HoldKey>,
    /// The build result of each explicit cold-build job by job id, kept while the job has a waiter, until the
    /// explicit waiter takes it (`await_explicit_build`), the last other waiter drops it (`init_root`), or the job
    /// ends with no waiter (`finish_job`).
    pub builds: HashMap<String, IndexResult>,
    /// For each explicit cold-build job id, the ids of the `init` and `index` requests its progress is pushed to
    /// (`push_build_progress`), in the order they attached: the request that queued it (`await_explicit_build`) and
    /// any `init` joined to it while under way (`init_root`). Each detaches when its wait ends
    /// (`detach_progress_request`), and the job's entry goes with its last request.
    pub progress_requests: HashMap<String, Vec<u64>>,
    /// How many callers wait on each job id (`await_job`); only those jobs' outcomes are kept.
    pub waiters: HashMap<String, usize>,
    /// Outcomes of finished jobs with waiters, until the last of them has taken it.
    pub outcomes: HashMap<String, JobOutcome>,
    /// The retry id of each failed job whose waiters follow it (`finish_job` counts them on the retry), kept until the
    /// failed job's last waiter has followed it (`await_job_until`).
    pub retries: HashMap<String, String>,
    /// Step results by job id, retained with the job outcome while any waiter remains.
    pub maintenance: HashMap<String, StepOutcome>,
    pub next_generation: u64,
    /// `stop` was called: no job is leased any more, and every waiter gives up.
    pub stopping: bool,
    /// The first stop owns teardown; later stops, including Drop, do nothing.
    pub stopped: bool,
    /// The job runner's thread has left its loop.
    pub runner_done: bool,
}

impl ServiceState {
    /// A state over `queue`, with every seed and cold build a previous builder left queued counted as building, under
    /// the root and folder it was queued with.
    pub fn new(queue: BuilderQueue) -> ServiceState {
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
            holds: HashMap::new(),
            building,
            failed_builds: HashSet::new(),
            plain_cold_builds: HashSet::new(),
            explicit_builds: HashSet::new(),
            builds: HashMap::new(),
            progress_requests: HashMap::new(),
            waiters: HashMap::new(),
            outcomes: HashMap::new(),
            retries: HashMap::new(),
            maintenance: HashMap::new(),
            next_generation: 1,
            stopping: false,
            stopped: false,
            runner_done: false,
        }
    }

    /// The hold of `key` when it is still the one of `generation`.
    pub fn hold_mut(&mut self, key: &HoldKey, generation: u64) -> Option<&mut Hold> {
        self.holds.get_mut(key).filter(|hold| hold.generation == generation)
    }

    /// Whether the hold of `key` and `generation` still takes writes: not released, this process's to write, and the
    /// service not stopping.
    pub fn is_live(&self, key: &HoldKey, generation: u64) -> bool {
        !self.stopping
            && self.holds.get(key).is_some_and(|hold| hold.generation == generation && !hold.closed && hold.owner)
    }
}
