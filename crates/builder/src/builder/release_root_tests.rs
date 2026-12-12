use std::sync::Arc;

use super::builder_test_support::{idle_shared, indexed_repo, service, LIMIT};
use super::caught_up::caught_up;
use super::finish_job::finish_job;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::release_root::release_root;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::try_acquire_writer_lock;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use ::store::Store;
use crate::JobKind;
use ::repo_state::git::temp_dir;
use super::builder_test_support::default_key;

#[test]
fn releasing_one_folder_leaves_the_roots_hold_in_another_folder() {
    let (shared, _) = idle_shared("release-root-folder");
    let alt = HoldKey { root: "/r".into(), folder: Some("cg-alt".into()) };
    shared.lock().holds.insert(default_key("/r"), Hold::opening(1));
    shared.lock().holds.insert(alt, Hold::opening(2));
    release_root(&shared, "/r", Some("cg-alt"));
    assert_eq!(shared.lock().holds.keys().cloned().collect::<Vec<_>>(), [default_key("/r")]);
}

mod integration {
    use super::*;

    #[test]
    fn idle_hold_release_remove_index_clears_open_intent() {
        use super::super::remove_index_root::remove_index_root;

        let root = indexed_repo("remove-index-open-intent");
        let (shared, _) = idle_shared("remove-index-open-intent");
        let key = HoldKey::of(&root, None);
        shared.lock().open_intents.insert(key.clone());
        assert_eq!(remove_index_root(&shared, root.to_str().unwrap(), None), Ok(true));
        assert!(!shared.lock().open_intents.contains(&key));
    }

    #[test]
    fn release_during_a_build_clears_the_open_intent_for_the_later_hold() {
        use std::time::Duration;
        use super::super::builder_test_support::{idle_shared_with, repo};
        use super::super::ensure_open_root::ensure_open_root;
        use super::super::EnsureOutcome;

        let root = repo("release-open-building");
        let (shared, _) = idle_shared_with("release-open-building", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(|_| None);
        });
        let key = HoldKey::of(&root, None);
        shared.lock().building.insert(key.clone());
        assert_eq!(
            ensure_open_root(&shared, root.to_str().unwrap(), None),
            EnsureOutcome::Building { root: key.root.clone() }
        );
        release_root(&shared, &key.root, None);
        shared.lock().building.remove(&key);
        assert_eq!(hold_root(&shared, &root, None), HoldResult::Opening);
        assert!(!shared.lock().holds[&key].open);
    }

    #[test]
    fn rit_a_release_of_a_seed_source_waits_out_the_seed_job_running_on_another_root() {
        let source = temp_dir("release-root-seed-source");
        let source = std::fs::canonicalize(&*source).unwrap().to_string_lossy().into_owned();
        let (shared, _) = idle_shared("release-root-seed-source");
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Held;
        // No writer.pid exists under the temp dir, so the release's free of it is a no-op; `owner` staying true
        // shows the release has not yet taken the hold's resources.
        hold.owner = true;
        let job = {
            let mut state = shared.lock();
            state.holds.insert(default_key(&source), hold);
            state.queue.enqueue_with_also_roots(JobKind::Seed, "/seed-target", None, &[], &[source.clone()]).unwrap();
            state.queue.lease().unwrap()
        };
        let releasing = {
            let (shared, source) = (shared.clone(), source.clone());
            std::thread::spawn(move || release_root(&shared, &source, None))
        };
        let mut state = shared.lock();
        while !state.holds[&default_key(&source)].closed {
            state = shared.wait(state, LIMIT);
        }
        // Closed, and waiting for the seed that reads the source: it cannot return while that job runs.
        assert!(!releasing.is_finished());
        assert!(state.holds[&default_key(&source)].owner, "the hold keeps what it holds until the seed ends");
        let _ = finish_job(&mut state, &job, Ok(None));
        drop(state);
        shared.notify();
        releasing.join().unwrap();
        assert!(shared.lock().holds.is_empty());
    }

    #[test]
    fn rit_release_frees_the_writer_slot_and_the_hold_and_a_hold_after_it_works_again() {
        let root = indexed_repo("release-root-repo");
        let (service, _) = service("release-root");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &key, None);
        release_root(&service.shared, &key, None);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        assert!(service.shared.lock().holds.is_empty());
        assert_eq!(service.freshness(&root), None);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }

    #[test]
    fn rit_a_release_waits_out_the_job_running_on_the_root_and_then_frees_writer_pid_and_hold() {
        let root = indexed_repo("release-root-running-repo");
        let (shared, _) = idle_shared("release-root-running");
        let key = root.to_string_lossy().into_owned();
        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
        assert!(matches!(taken, WriterAcquire::Acquired { .. }));
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Held;
        hold.owner = true;
        hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
        let job = {
            let mut state = shared.lock();
            state.holds.insert(default_key(&key), hold);
            state.queue.enqueue(JobKind::Sync, &key, None, &[]).unwrap();
            state.queue.lease().unwrap()
        };
        let releasing = {
            let (shared, key) = (shared.clone(), key.clone());
            std::thread::spawn(move || release_root(&shared, &key, None))
        };
        let mut state = shared.lock();
        while !state.holds[&default_key(&key)].closed {
            state = shared.wait(state, LIMIT);
        }
        // Closed, and waiting for the job: it cannot return while the job runs.
        assert!(!releasing.is_finished());
        assert!(state.holds[&default_key(&key)].store.is_some(), "the index stays open for the job");
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
        let _ = finish_job(&mut state, &job, Ok(None));
        drop(state);
        shared.notify();
        releasing.join().unwrap();
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        assert!(shared.lock().holds.is_empty());
    }

    #[test]
    fn rit_a_release_frees_writer_pid_while_the_hold_is_still_in_the_map() {
        use std::sync::{mpsc, Mutex};
        use std::time::Instant;
        use super::super::builder_test_support::{idle_shared_with, LONG};

        let root = indexed_repo("release-root-order-repo");
        let key = root.to_string_lossy().into_owned();
        let (at_log, heard) = mpsc::channel();
        let (ack, acknowledged) = mpsc::channel();
        let acknowledged = Mutex::new(acknowledged);
        let expected = format!("the index of {key} is still open elsewhere; it closes when that ends");
        let (shared, _) = idle_shared_with("release-root-order", |options| {
            options.log = Arc::new(move |line| {
                if line == expected {
                    at_log.send(()).unwrap();
                    acknowledged.lock().unwrap().recv_timeout(LONG).unwrap();
                }
            });
        });
        assert!(matches!(try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap(), WriterAcquire::Acquired { .. }));
        let store = Arc::new(Store::open_writer(&database_path(&root)).unwrap());
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Held;
        hold.owner = true;
        hold.store = Some(store.clone());
        shared.lock().holds.insert(default_key(&key), hold);
        let releasing = {
            let (shared, key) = (shared.clone(), key.clone());
            std::thread::spawn(move || release_root(&shared, &key, None))
        };
        heard.recv_timeout(LONG).unwrap();
        let state = shared.lock();
        assert!(state.holds.contains_key(&default_key(&key)));
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
        ack.send(()).unwrap();
        let deadline = Instant::now() + LONG;
        // Swapping the writer release and hold removal blocks on this state lock before freeing writer.pid,
        // so the hang guard fails. The real file has no event to wait on, so yield between checks.
        while read_writer_lock(&root, WRITER_LOCK_FILE).is_some() {
            assert!(Instant::now() < deadline, "hang guard: writer.pid was not freed while the hold stayed in the map");
            std::thread::yield_now();
        }
        assert!(state.holds.contains_key(&default_key(&key)), "writer.pid was freed while the hold was still in the map");
        drop(state);
        releasing.join().unwrap();
        assert!(shared.lock().holds.is_empty());
        drop(store);
    }

    #[test]
    fn a_root_not_held_is_released_at_once() {
        let (service, recorded) = service("release-root-unheld");
        release_root(&service.shared, "/nowhere", None);
        assert!(recorded.jobs.all().is_empty());
    }
}
