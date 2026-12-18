// codechi:test rit
use super::builder_test_support::{indexed_repo, service};
use super::caught_up::caught_up;
use super::close_held_root::close_held_root;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::rehold_root::rehold_root;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use super::builder_test_support::default_key;

mod integration {
    use super::*;
    use std::path::Path;
    use std::sync::{mpsc, Arc, OnceLock, Weak};
    use std::time::{Duration, Instant};

    use super::super::builder_test_support::{idle_shared_with, write, OtherProcess};
    use ::host_lock::writer::is_rebuild_in_progress;
    use super::super::finish_job::finish_job;
    use super::super::run_job::run_job;
    use super::super::service_shared::ServiceShared;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use crate::seed::discard_index_files;
    use ::host_lock::writer::writer_pid_path;
    use crate::JobKind;
    use ::index::{index_repo, IndexOptions, NoSearchSink};
    use ::store::{location::database_path, Store};

    fn close_index(shared: &Arc<ServiceShared>, root: &Path) {
        hold_then_close(shared, root);
        discard_index_files(root, None).unwrap();
    }

    fn hold_then_close(shared: &Arc<ServiceShared>, root: &Path) {
        assert_eq!(hold_root(shared, root, None), HoldResult::Opening);
        for _ in 0..2 {
            let job = shared.lock().queue.lease(crate::Runner::Second).unwrap();
            let outcome = run_job(shared, &job);
            assert!(outcome.is_ok());
            assert!(finish_job(&mut shared.lock(), &job, outcome).is_empty());
        }
        assert_eq!(hold_root(shared, root, None), HoldResult::Held);
        caught_up(shared, &root.to_string_lossy(), None);
        assert_eq!(close_held_root(shared, root, None), Ok(()));
    }

    #[test]
    fn zit_a_hold_racing_the_index_layer_rehold_answers_rebuilding_and_queues_no_open() {
        let root = indexed_repo("rehold-racing-hold");
        let key = root.to_string_lossy().into_owned();
        let shared_slot: Arc<OnceLock<Weak<ServiceShared>>> = Arc::new(OnceLock::new());
        let seen = Arc::new(OnceLock::new());
        let (to_shared, to_seen, to_root, to_key) = (shared_slot.clone(), seen.clone(), root.to_path_buf(), key.clone());
        let (shared, _) = idle_shared_with("rehold-racing-hold", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(move |name| {
                if name == "CCTING_NO_AUTO_SEED" && to_seen.get().is_none() {
                    if let Some(shared) = to_shared.get().and_then(Weak::upgrade) {
                        let answer = hold_root(&shared, &to_root, None);
                        let open = shared.lock().queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == to_key);
                        assert!(to_seen.set((answer, open)).is_ok());
                    }
                }
                None
            });
        });
        close_index(&shared, &root);
        assert!(shared_slot.set(Arc::downgrade(&shared)).is_ok());
        assert_eq!(rehold_root(&shared, &root, None), Ok(()));
        assert_eq!(seen.get(), Some(&(HoldResult::Rebuilding, false)));
    }

    #[test]
    fn zit_a_nested_root_under_an_indexed_ancestor_gets_its_own_cold_build_on_rehold() {
        let outer = indexed_repo("rehold-indexed-ancestor");
        let inner = outer.join("inner");
        write(&inner, "src/inner.rs", "pub fn inner() {}\n");
        let store = Store::open_writer(&database_path(&inner)).unwrap();
        index_repo(&inner, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        store.close().unwrap();
        let (shared, _) = idle_shared_with("rehold-nested-root", |options| options.timing.open_wait = Duration::ZERO);
        close_index(&shared, &inner);
        assert_eq!(rehold_root(&shared, &inner, None), Ok(()));
        let state = shared.lock();
        let key = inner.to_string_lossy().into_owned();
        assert!(state.queue.state().waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == key));
        assert!(!state.holds.contains_key(&default_key(&outer.to_string_lossy().into_owned())));
        assert_eq!(read_writer_lock(&inner, REBUILD_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }

    #[test]
    fn zit_no_queue_releases_locks_before_leaving_building() {
        let root = indexed_repo("rehold-no-queue-order");
        let key = root.to_string_lossy().into_owned();
        let (entered, observed) = mpsc::channel();
        let (shared, _) = idle_shared_with("rehold-no-queue-order", |options| {
            options.env = Arc::new(move |name| {
                if name == "CCTING_NO_AUTO_SEED" {
                    entered.send(()).unwrap();
                    return Some("1".into());
                }
                None
            });
        });
        close_index(&shared, &root);
        assert!(shared.lock().building.contains(&default_key(&key)));
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).unwrap().pid, std::process::id());
        std::thread::scope(|scope| {
            let state = shared.lock();
            let worker = scope.spawn(|| rehold_root(&shared, &root, None));
            let entered = observed.recv_timeout(Duration::from_secs(10)).is_ok();
            let deadline = Instant::now() + Duration::from_secs(10);
            while entered && Instant::now() < deadline
                && (read_writer_lock(&root, REBUILD_LOCK_FILE).is_some()
                    || read_writer_lock(&root, WRITER_LOCK_FILE).is_some())
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            let released = read_writer_lock(&root, REBUILD_LOCK_FILE).is_none()
                && read_writer_lock(&root, WRITER_LOCK_FILE).is_none();
            drop(state);
            assert_eq!(worker.join().unwrap(), Ok(()));
            assert!(entered, "rehold did not reach the no-auto-seed check");
            assert!(released, "writer.pid and rebuild.pid must be released while the service lock is held");
        });
        let state = shared.lock();
        assert!(!state.building.contains(&default_key(&key)));
        let queue = state.queue.state();
        assert!(queue.waiting.iter().chain(queue.running.iter()).all(|job|
            job.root != key || !matches!(job.kind, JobKind::ColdBuild | JobKind::Open)));
    }

    #[test]
    fn zit_rehold_unbuilt_overlay_with_seeding_off_releases_locks_without_queueing() {
        let base = indexed_repo("rehold-overlay-base");
        let root = indexed_repo("rehold-overlay-no-seed");
        let key = root.to_string_lossy().into_owned();
        let (shared, _) = idle_shared_with("rehold-overlay-no-seed", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(|name| (name == "CCTING_NO_AUTO_SEED").then(|| "1".into()));
        });
        close_index(&shared, &root);
        register_project(&shared.options.state_dir, &root, &RegisterOptions {
            base: Some(base.to_string_lossy().into_owned()),
            kind: Some(ProjectKind::Overlay),
            ..RegisterOptions::default()
        }).unwrap();
        assert!(shared.lock().building.contains(&default_key(&key)));
        assert!(writer_pid_path(&root, WRITER_LOCK_FILE).exists());
        assert!(writer_pid_path(&root, REBUILD_LOCK_FILE).exists());
        std::thread::scope(|scope| {
            let (finished, observed) = mpsc::channel();
            let (worker_shared, worker_root) = (&shared, &root);
            let worker = scope.spawn(move || {
                assert_eq!(rehold_root(worker_shared, worker_root, None), Ok(()));
                finished.send(()).unwrap();
            });
            let returned = observed.recv_timeout(Duration::from_secs(10)).is_ok();
            if !returned {
                shared.lock().stopping = true;
                shared.notify();
            }
            worker.join().unwrap();
            assert!(returned, "rehold did not return with seeding off");
        });
        let state = shared.lock();
        let queue = state.queue.state();
        assert!(queue.waiting.iter().chain(queue.running.iter()).all(|job|
            job.root != key || !matches!(job.kind, JobKind::Open | JobKind::ColdBuild)));
        assert!(!state.building.contains(&default_key(&key)));
        assert!(!state.holds.contains_key(&default_key(&key)));
        assert!(!writer_pid_path(&root, WRITER_LOCK_FILE).exists());
        assert!(!writer_pid_path(&root, REBUILD_LOCK_FILE).exists());
    }

    #[test]
    fn zit_foreign_rebuild_without_queued_build_releases_our_hold() {
        let root = indexed_repo("rehold-foreign-rebuild");
        let key = root.to_string_lossy().into_owned();
        let (shared, _) = idle_shared_with("rehold-foreign-rebuild", |options| {
            options.env = Arc::new(|_| None);
        });
        close_index(&shared, &root);
        let other = OtherProcess::start();
        other.holds(&root, REBUILD_LOCK_FILE);
        let foreign = read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap();
        assert_eq!(foreign.pid, other.0.id());
        assert!(is_rebuild_in_progress(&root));
        assert_eq!(rehold_root(&shared, &root, None), Ok(()));
        let state = shared.lock();
        assert!(!state.building.contains(&default_key(&key)), "no queued cold build owns building");
        let queue = state.queue.state();
        assert!(queue.waiting.iter().chain(queue.running.iter()).all(|job| job.root != key));
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), Some(foreign));
    }

    #[test]
    fn zit_failed_open_returns_its_message_and_frees_the_rebuild_lock() {
        let root = indexed_repo("rehold-failed-open");
        let key = default_key(root.to_string_lossy());
        let (shared, _) = idle_shared_with("rehold-failed-open", |options| options.timing.open_wait = Duration::ZERO);
        hold_then_close(&shared, &root);
        assert!(writer_pid_path(&root, REBUILD_LOCK_FILE).exists());
        std::thread::scope(|scope| {
            let state = shared.lock();
            let generation = state.next_generation;
            let worker = scope.spawn(|| rehold_root(&shared, &root, None));
            let (mut state, _) = shared.changed.wait_timeout_while(state, Duration::from_secs(10), |state| {
                !state.holds.contains_key(&key)
            }).unwrap();
            let job = state.queue.lease(crate::Runner::Second);
            if let Some(hold) = state.hold_mut(&key, generation) {
                hold.phase = HoldPhase::Failed("base is moving".into());
            } else {
                state.stopping = true;
            }
            drop(state);
            shared.notify();
            assert_eq!(job.unwrap().kind, JobKind::Open);
            assert_eq!(worker.join().unwrap(), Err("base is moving".into()));
        });
        assert!(!writer_pid_path(&root, REBUILD_LOCK_FILE).exists());
        assert!(!shared.lock().building.contains(&key));
    }

    #[test]
    fn rit_a_closed_index_root_is_held_again_and_its_rebuild_lock_freed() {
        let root = indexed_repo("rehold-root-repo");
        let (service, _) = service("rehold-root");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &key, None);
        assert_eq!(close_held_root(&service.shared, &root, None), Ok(()));
        assert_eq!(rehold_root(&service.shared, &root, None), Ok(()));
        let state = service.shared.lock();
        let hold = &state.holds[&default_key(&key)];
        assert_eq!((&hold.phase, hold.owner), (&HoldPhase::Held, true));
        assert!(!state.building.contains(&default_key(&key)));
        drop(state);
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }
}
