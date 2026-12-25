use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use super::{BuilderQueue, JobKind, QueueClock, QueuedJob};
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;

pub(super) struct TestClock(AtomicU64);

impl TestClock {
    pub(super) fn at(ms: u64) -> Arc<TestClock> {
        Arc::new(TestClock(AtomicU64::new(ms)))
    }

    pub(super) fn set(&self, ms: u64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl QueueClock for TestClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

pub(super) fn open_queue(name: &str) -> (TestDir, Arc<TestClock>, BuilderQueue) {
    let dir = temp_dir(&format!("queue-{name}"));
    let clock = TestClock::at(1_000);
    let queue = BuilderQueue::open(&dir, clock.clone()).unwrap();
    (dir, clock, queue)
}

pub(super) fn job(id: &str, kind: JobKind, root: &str) -> QueuedJob {
    QueuedJob {
        id: id.to_string(),
        kind,
        root: root.to_string(),
        folder: None,
        paths: Vec::new(),
        also_roots: Vec::new(),
        attempt: 0,
        not_before_ms: 0,
        graph: None,
    }
}

impl BuilderQueue {
    pub(crate) fn lease_next(&mut self) -> Option<QueuedJob> {
        let jobs = self.unclassified();
        self.record_runners(super::classify_jobs(self.path.parent().unwrap(), jobs));
        self.pending_runners(&Default::default()).iter().find_map(|runner| self.lease(runner))
    }
}

pub(super) fn graph_target(dir: &str, branch: &str, commit: &str, parent: Option<&str>) -> super::GraphTarget {
    super::GraphTarget {
        repository: "/repo/.git".into(),
        dir: dir.into(),
        branch: branch.into(),
        commit: commit.into(),
        parent: parent.map(str::to_owned),
        scope_digest: "scope".into(),
    }
}

pub(super) fn graph_job(id: &str, kind: JobKind, target: super::GraphTarget) -> QueuedJob {
    QueuedJob { graph: Some(target.clone()), ..job(id, kind, &target.dir) }
}
