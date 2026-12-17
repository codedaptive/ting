// codechi:test rit
use std::cell::Cell;
use std::path::Path;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::builder_test_support::idle_shared_with;
use super::finish_job::finish_job;
use super::job_outcome::JobOutcome;
use super::root_key::root_key;
use super::seed_or_build_with::seed_or_build_with;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::{JobKind, QueuedJob};
use ::repo_state::git::temp_dir;
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;

fn shared(name: &str, wait: Duration) -> Arc<ServiceShared> {
    idle_shared_with(name, |options| options.timing.open_wait = wait).0
}

fn finish_seed(shared: Arc<ServiceShared>, outcome: JobOutcome) -> JoinHandle<QueuedJob> {
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut state = shared.lock();
        loop {
            if let Some(job) = state.queue.lease() {
                // The seed job body (`seed_job_with`) takes its target out of `building` before the job finishes.
                state.building.remove(&default_key(&root_key(Path::new(&job.root))));
                finish_job(&mut state, &job, outcome);
                shared.notify();
                return job;
            }
            let now = Instant::now();
            assert!(now < deadline, "seed job was not queued");
            state = shared.wait(state, deadline - now);
        }
    })
}

mod integration {
    use super::*;

    #[test]
    fn zit_no_source_answers_none_and_queues_nothing() {
        let wt = temp_dir("seed-decision-no-source-wt");
        let shared = shared("seed-decision-no-source", Duration::from_millis(20));
        let called = Cell::new(false);
        let outcome = seed_or_build_with(&shared, &wt, None, false, &|path| {
            assert_eq!(path, &*wt);
            called.set(true);
            None
        });
        assert_eq!(outcome, None);
        assert!(called.get());
        assert_eq!(shared.lock().queue.state().waiting.len(), 0);
    }

    #[test]
    fn zit_successful_seed_answers_ready_and_queues_only_one_seed_for_the_source() {
        let wt = temp_dir("seed-decision-ready-wt");
        let source = temp_dir("seed-decision-ready-source");
        let shared = shared("seed-decision-ready", Duration::from_secs(1));
        let runner = finish_seed(Arc::clone(&shared), Ok(None));
        let outcome = seed_or_build_with(&shared, &wt, None, false, &|_| Some((wt.to_path_buf(), source.to_path_buf())));
        let seed = runner.join().unwrap();
        let key = root_key(&wt);
        assert_eq!(outcome, Some(EnsureOutcome::Ready { root: key.clone() }));
        assert_eq!(seed.kind, JobKind::Seed);
        assert_eq!(seed.root, key);
        assert_eq!(seed.also_roots, vec![root_key(&source)]);
        assert!(seed.paths.is_empty());
        let queue = shared.lock().queue.state();
        assert_eq!(queue.waiting.iter().filter(|job| job.kind == JobKind::Seed).count(), 0);
        assert!(queue.running.is_none());
        assert!(queue.waiting.iter().all(|job| job.kind != JobKind::ColdBuild));
        assert_eq!(queue.waiting.iter().filter(|job| job.kind == JobKind::Open).count(), 1);
    }

    #[test]
    fn zit_another_call_while_seed_is_queued_answers_building_without_a_duplicate() {
        let wt = temp_dir("seed-decision-repeat-wt");
        let source = temp_dir("seed-decision-repeat-source");
        let shared = shared("seed-decision-repeat", Duration::from_millis(20));
        let find = |_: &Path| Some((wt.to_path_buf(), source.to_path_buf()));
        let expected = Some(EnsureOutcome::Building { root: root_key(&wt) });
        assert_eq!(seed_or_build_with(&shared, &wt, None, false, &find), expected);
        assert_eq!(seed_or_build_with(&shared, &wt, None, false, &find), expected);
        let queue = shared.lock().queue.state();
        assert!(queue.running.is_none());
        assert_eq!(queue.waiting.len(), 1);
        assert_eq!(queue.waiting[0].kind, JobKind::Seed);
    }

    #[test]
    fn zit_failed_seed_answers_no_index_and_the_next_ensure_queues_a_seed_again() {
        let wt = temp_dir("seed-decision-failed-wt");
        let source = temp_dir("seed-decision-failed-source");
        let shared = shared("seed-decision-failed", Duration::from_secs(1));
        let runner = finish_seed(Arc::clone(&shared), Err(WatchSyncError::Failed("x".into())));
        let find = |_: &Path| Some((wt.to_path_buf(), source.to_path_buf()));
        let outcome = seed_or_build_with(&shared, &wt, None, false, &find);
        assert_eq!(runner.join().unwrap().kind, JobKind::Seed);
        assert_eq!(outcome, Some(EnsureOutcome::NoIndex { worktree: Some(root_key(&wt)), unbuilt: None }));
        let state = shared.lock();
        assert!(state.failed_builds.is_empty());
        let queue = state.queue.state();
        assert!(queue.running.iter().chain(&queue.waiting).all(|job| job.kind != JobKind::ColdBuild));
        drop(state);
        // Stand in for seed_job_with's clean-up; finish_seed only finishes the queued job.
        shared.lock().building.remove(&default_key(&root_key(&wt)));
        let outcome = seed_or_build_with(&shared, &wt, None, false, &find);
        assert_eq!(outcome, Some(EnsureOutcome::Building { root: root_key(&wt) }));
        let queue = shared.lock().queue.state();
        assert_eq!(queue.waiting.len(), 1);
        assert_eq!(queue.waiting[0].kind, JobKind::Seed);
        assert_eq!(queue.waiting[0].root, root_key(&wt));
        assert!(queue.running.iter().chain(&queue.waiting).all(|job| job.kind != JobKind::ColdBuild));
    }

    #[test]
    fn zit_unfinished_seed_answers_building_and_remains_waiting() {
        let wt = temp_dir("seed-decision-wait-wt");
        let source = temp_dir("seed-decision-wait-source");
        let shared = shared("seed-decision-wait", Duration::from_millis(20));
        let outcome = seed_or_build_with(&shared, &wt, None, false, &|_| Some((wt.to_path_buf(), source.to_path_buf())));
        assert_eq!(outcome, Some(EnsureOutcome::Building { root: root_key(&wt) }));
        let queue = shared.lock().queue.state();
        assert!(queue.running.is_none());
        assert_eq!(queue.waiting.len(), 1);
        assert_eq!(queue.waiting[0].kind, JobKind::Seed);
        assert_eq!(queue.waiting[0].root, root_key(&wt));
    }
}
