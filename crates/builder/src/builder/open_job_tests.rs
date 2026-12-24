// codechi:test rit
use std::time::{Duration, Instant};

use super::builder_test_support::{idle_shared, idle_shared_with, indexed_repo, OtherProcess};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::open_index_writer::take_opened_with;
use super::open_job::open_job;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;

#[test]
fn a_hold_released_while_its_open_waited_opens_nothing() {
    let root = indexed_repo("open-job-closed-repo");
    let (shared, _) = idle_shared("open-job-closed");
    let key = root.to_string_lossy().into_owned();
    let mut hold = Hold::opening(1);
    hold.closed = true;
    shared.lock().holds.insert(default_key(&key), hold);
    assert_eq!(open_job(&shared, &key, None, None, None), Ok(()));
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    assert!(shared.lock().holds[&default_key(&key)].store.is_none());
}

mod integration {
    use super::*;
    use super::super::builder_test_support::repo;
    use super::super::record_deadline_failure::record_deadline_failure;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use crate::QueuedJob;

    #[test]
    fn a_deadline_stopped_overlay_open_lets_go_and_its_stop_text_fails_the_layer() {
        let stop = "open job stopped at its deadline of 100 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work";
        let (shared, _) = idle_shared("open-deadline");
        let base = indexed_repo("open-deadline-base");
        let root = repo("open-deadline-overlay");
        let key = default_key(root.to_string_lossy());
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.to_string_lossy().into_owned()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        {
            let mut state = shared.lock();
            state.holds.insert(key.clone(), Hold::opening(1));
            state.layer_builds_owed.insert(key.clone());
            state.layer_failures.insert(key.clone(), "old".into());
        }
        let cancel = std::sync::atomic::AtomicBool::new(true);
        assert_eq!(open_job(&shared, &key.root, None, Some(&cancel), None), Ok(()));
        {
            let state = shared.lock();
            assert!(!state.layer_failures.contains_key(&key));
            assert!(state.layer_builds_owed.contains(&key));
            assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
        }
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        let job = QueuedJob {
            id: "open".into(),
            kind: JobKind::Open,
            root: key.root.clone(),
            folder: None,
            paths: vec![],
            also_roots: vec![],
            attempt: 0,
            not_before_ms: 0,
        };
        record_deadline_failure(&mut shared.lock(), &job, stop);
        let state = shared.lock();
        assert_eq!(state.layer_failures[&key], stop);
        assert_eq!(state.holds[&key].phase, HoldPhase::Failed(stop.into()));
        assert!(!state.layer_builds_owed.contains(&key));
    }

    #[test]
    fn a_gone_overlay_fails_without_recreating_its_folder_or_queueing_its_base() {
        let (shared, _) = idle_shared("open-gone");
        let base = indexed_repo("open-gone-base");
        let root = repo("open-gone-overlay");
        let key = default_key(root.to_string_lossy());
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.to_string_lossy().into_owned()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        shared.lock().holds.insert(key.clone(), Hold::opening(1));
        drop(root);

        let message = format!("{} is gone", key.root);
        assert_eq!(open_job(&shared, &key.root, None, None, None), Err(WatchSyncError::Failed(message.clone())));
        assert!(!std::path::Path::new(&key.root).exists());
        let state = shared.lock();
        assert_eq!(state.layer_failures[&key], message);
        assert!(state.queue.state().waiting.is_empty());
    }

    // Fork holder.ts:364-373.
    #[test]
    fn rit_a_queued_open_of_a_root_another_process_rebuilds_serves_nothing_and_does_not_take_writer_pid() {
        let root = indexed_repo("rebuilt-open-repo");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared("rebuilt-open");
        other.holds(&root, REBUILD_LOCK_FILE);
        let key = root.to_string_lossy().into_owned();
        shared.lock().holds.insert(default_key(&key), Hold::opening(1));
        let before = Instant::now();
        assert_eq!(open_job(&shared, &key, None, None, None), Ok(()), "not a failure");
        let after = Instant::now();
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None, "writer.pid is not taken");
        let state = shared.lock();
        let hold = &state.holds[&default_key(&key)];
        let own_retry = shared.options.timing.own_retry;
        match hold.phase {
            HoldPhase::Foreign { next_try } => assert!(next_try >= before + own_retry && next_try <= after + own_retry),
            ref phase => panic!("expected Foreign, got {phase:?}"),
        }
        assert!(!hold.owner && hold.store.is_none() && hold.watch.is_none() && hold.caught_up);
        assert!(state.queue.state().waiting.is_empty(), "no catch-up is queued");
    }

    #[test]
    fn rit_the_open_takes_the_writer_slot_opens_the_index_watches_and_queues_the_catch_up() {
        let root = indexed_repo("open-job-repo");
        let (shared, recorded) = idle_shared("open-job");
        let key = root.to_string_lossy().into_owned();
        shared.lock().holds.insert(default_key(&key), Hold::opening(1));
        assert_eq!(open_job(&shared, &key, None, None, None), Ok(()));
        let watch = {
            let mut state = shared.lock();
            let hold = state.holds.get_mut(&default_key(&key)).unwrap();
            assert_eq!((hold.phase.clone(), hold.owner, hold.store.is_some()), (HoldPhase::Held, true, true));
            let waiting: Vec<JobKind> = state.queue.state().waiting.iter().map(|job| job.kind).collect();
            assert_eq!(waiting, [JobKind::CatchUp]);
            state.holds.get_mut(&default_key(&key)).unwrap().watch.take().expect("a watcher")
        };
        assert!(watch.is_active());
        drop(watch);
        let writer = read_writer_lock(&root, WRITER_LOCK_FILE).unwrap();
        assert_eq!((writer.pid, writer.mode.as_str()), (std::process::id(), "builder"));
        assert!(recorded.logs.all().iter().any(|l| l.starts_with(&format!("File watcher active for {key}"))));
    }

    #[test]
    fn a_foreign_overlay_open_keeps_owed_work_and_the_recorded_failure() {
        let (shared, _) = idle_shared("open-foreign-overlay");
        let base = indexed_repo("open-foreign-base");
        let root = repo("open-foreign-overlay-root");
        let key = default_key(root.to_string_lossy());
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.to_string_lossy().into_owned()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        let other = OtherProcess::start();
        other.holds(&root, WRITER_LOCK_FILE);
        {
            let mut state = shared.lock();
            state.holds.insert(key.clone(), Hold::opening(1));
            state.layer_builds_owed.insert(key.clone());
            state.layer_failures.insert(key.clone(), "old".into());
        }
        assert_eq!(open_job(&shared, &key.root, None, None, None), Ok(()));
        let state = shared.lock();
        assert!(matches!(state.holds[&key].phase, HoldPhase::Foreign { .. }));
        assert!(state.layer_builds_owed.contains(&key));
        assert_eq!(state.layer_failures[&key], "old");
    }

    #[test]
    fn rit_a_root_another_live_process_writes_is_held_without_writes() {
        let root = indexed_repo("open-job-foreign-repo");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared("open-job-foreign");
        other.holds(&root, WRITER_LOCK_FILE);
        let key = root.to_string_lossy().into_owned();
        shared.lock().holds.insert(default_key(&key), Hold::opening(1));
        assert_eq!(open_job(&shared, &key, None, None, None), Ok(()));
        let state = shared.lock();
        let hold = &state.holds[&default_key(&key)];
        assert!(matches!(hold.phase, HoldPhase::Foreign { .. }), "{:?}", hold.phase);
        assert!(!hold.owner && hold.store.is_none() && hold.watch.is_none() && hold.caught_up);
        assert!(state.queue.state().waiting.is_empty(), "no catch-up for a root this process does not write");
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(other.0.id()), "the owner's record stays");
    }

    #[test]
    fn rit_an_open_that_ends_after_a_stop_began_keeps_no_watcher_and_queues_no_catch_up() {
        let root = indexed_repo("open-job-stopping-repo");
        let (shared, _) = idle_shared("open-job-stopping");
        let key = root.to_string_lossy().into_owned();
        {
            let mut state = shared.lock();
            state.holds.insert(default_key(&key), Hold::opening(1));
            state.stopping = true;
        }
        assert_eq!(open_job(&shared, &key, None, None, None), Ok(()));
        let state = shared.lock();
        let hold = &state.holds[&default_key(&key)];
        assert!(hold.owner && hold.store.is_some() && hold.watch.is_none(), "released by the stop, which owns it now");
        assert!(state.queue.state().waiting.is_empty());
    }

    #[test]
    fn rit_an_index_another_connection_is_writing_fails_the_open_with_the_services_busy_timeout() {
        let root = indexed_repo("open-job-busy-repo");
        let (shared, _) = idle_shared_with("open-job-busy", |o| o.timing.store_busy_timeout = Duration::from_millis(200));
        let key = root.to_string_lossy().into_owned();
        shared.lock().holds.insert(default_key(&key), Hold::opening(1));
        let other = rusqlite::Connection::open(database_path(&root)).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        let _ = take_opened_with();
        let outcome = open_job(&shared, &key, None, None, None);
        let timeouts = take_opened_with();
        other.execute_batch("ROLLBACK").unwrap();
        assert!(matches!(outcome, Err(WatchSyncError::Failed(_))), "{outcome:?}");
        assert_eq!(timeouts, [shared.options.timing.store_busy_timeout], "the store is asked exactly once");
        assert_eq!(timeouts[0], Duration::from_millis(200), "the fixture's service timeout");
        assert_ne!(timeouts[0], Duration::from_secs(30), "not open_writer's default");
        assert!(matches!(shared.lock().holds[&default_key(&key)].phase, HoldPhase::Failed(_)));
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None, "writer.pid is let go");
    }
}
