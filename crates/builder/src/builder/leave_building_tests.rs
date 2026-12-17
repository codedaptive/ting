// codechi:test zit
use super::builder_test_support::{idle_shared_with, indexed_repo, repo, HANG};
use super::cold_build_job::cold_build_job;
use super::ensure_open_root::ensure_open_root;
use super::finish_job::finish_job;
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::idle_hold_release::idle_hold_release;
use super::remove_index_root::remove_index_root;
use super::run_job::run_job;
use super::seed_job::seed_job;
use super::{EnsureOutcome, service_shared::ServiceShared};
use crate::queue::queue_test_support::TestClock;
use crate::{BuildSize, JobKind, QueueClock, QueuedJob, Runner};
use std::sync::Arc;
use std::time::{Duration, Instant};

mod integration {
    use super::*;

    fn finish_next(shared: &Arc<ServiceShared>) {
        let job = {
            let mut state = shared.lock();
            state.queue.lease(Runner::Main).or_else(|| state.queue.lease(Runner::Second)).unwrap()
        };
        let result = run_job(shared, &job);
        assert!(result.is_ok(), "job {:?}: {result:?}", job.kind);
        finish_job(&mut shared.lock(), &job, result);
        shared.notify();
    }

    fn leaves_no_open_hold(case: &str) {
        let root = repo(&format!("leave-building-{case}"));
        let clock = TestClock::at(1000);
        let (shared, _) = idle_shared_with(case, |options| {
            options.clock = clock.clone();
            options.timing.open_wait = Duration::ZERO;
            options.timing.hold_idle_timeout = Some(Duration::from_millis(100));
            options.env = Arc::new(|_| None);
        });
        let key = HoldKey::of(&root, None);
        let path = root.to_str().unwrap();

        if case == "remove" {
            assert_eq!(hold_root(&shared, &root, None), HoldResult::Opening);
            let job = {
                let mut state = shared.lock();
                state.queue.lease(Runner::Main).or_else(|| state.queue.lease(Runner::Second)).unwrap()
            };
            let worker_shared = shared.clone();
            let worker_path = path.to_owned();
            let worker = std::thread::spawn(move || remove_index_root(&worker_shared, &worker_path, None));
            let deadline = Instant::now() + HANG;
            let mut state = shared.lock();
            while !state.building.contains(&key) || !state.holds.get(&key).is_some_and(|hold| hold.closed) {
                let remaining = deadline.saturating_duration_since(Instant::now());
                assert!(!remaining.is_zero(), "removal did not enter its held phase");
                state = shared.wait(state, remaining.min(Duration::from_secs(1)));
            }
            drop(state);
            assert_eq!(ensure_open_root(&shared, path, None), EnsureOutcome::Building { root: key.root.clone() });
            assert!(shared.lock().open_intents.contains(&key));
            let result = run_job(&shared, &job);
            assert!(result.is_ok());
            finish_job(&mut shared.lock(), &job, result);
            shared.notify();
            assert_eq!(worker.join().unwrap(), Ok(false));
            let store = ::store::Store::open_writer(&::store::location::database_path(&root)).unwrap();
            ::index::index_repo(&root, &store, &::index::IndexOptions::default(), &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
            store.close().unwrap();
        } else {
            shared.lock().building.insert(key.clone());
            assert_eq!(ensure_open_root(&shared, path, None), EnsureOutcome::Building { root: key.root.clone() });
            assert!(shared.lock().open_intents.contains(&key));
            match case {
                "cold" => assert_eq!(cold_build_job(&shared, "cold", path, None), Ok(())),
                "seed" => {
                    let source = indexed_repo("leave-building-seed-source");
                    let job = QueuedJob {
                        id: "seed".into(), kind: JobKind::Seed, root: path.into(), folder: None,
                        paths: vec![], also_roots: vec![source.to_str().unwrap().into()], attempt: 0,
                        not_before_ms: 0, size: BuildSize::Large,
                    };
                    assert_eq!(seed_job(&shared, &job), Ok(()));
                }
                _ => unreachable!(),
            }
        }
        assert!(!shared.lock().building.contains(&key));
        assert_eq!(hold_root(&shared, &root, None), HoldResult::Opening);
        let open = shared.lock().holds[&key].open;
        finish_next(&shared);
        finish_next(&shared);
        idle_hold_release(&shared, clock.now_ms());
        clock.set(1100);
        idle_hold_release(&shared, clock.now_ms());
        let remains = shared.lock().holds.contains_key(&key);
        assert!(!open, "{case}: a later plain hold must not be open");
        assert!(!remains, "{case}: the idle hold must be released");
    }

    #[test]
    fn cold_build_end() {
        leaves_no_open_hold("cold");
    }

    #[test]
    fn seed_job_end() {
        leaves_no_open_hold("seed");
    }

    #[test]
    fn remove_index_end() {
        leaves_no_open_hold("remove");
    }
}
