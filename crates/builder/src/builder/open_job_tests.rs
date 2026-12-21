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
    use crate::registry::{register_project, ProjectKind, RegisterOptions};

    #[test]
    fn an_unfinished_layer_another_writer_holds_is_owed_its_build_reopens_once_and_never_loops() {
        use ::store::{LayeredStore, Store};
        #[derive(Clone, Copy)]
        enum Writer { RebuildPid, PriorBuild, WriterPid }
        let mut failed = Vec::new();
        for (name, writer, finished) in [
            ("rebuild.pid", Writer::RebuildPid, false),
            ("writer.pid", Writer::WriterPid, false),
            ("prior_build", Writer::PriorBuild, false),
            ("finished layer, rebuild.pid", Writer::RebuildPid, true),
        ] {
            let result = std::panic::catch_unwind(|| {
                let (shared, _) = idle_shared_with(&format!("open-foreign-layer-{name}"),
                    |o| o.timing.own_retry = Duration::from_secs(3600));
                let base = indexed_repo(&format!("open-foreign-layer-{name}-base"));
                let root = repo(&format!("open-foreign-layer-{name}-overlay"));
                let key = default_key(root.to_string_lossy());
                let opts = RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base.to_string_lossy().into_owned()),
                    ..Default::default()
                };
                register_project(&shared.options.state_dir, &root, &opts).unwrap();
                if finished {
                    let reader = Store::open_reader(&database_path(&base)).unwrap();
                    let layer = LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
                    layer.finish_index_job(&Default::default(), &[], 1).unwrap();
                    drop(layer);
                }
                shared.lock().holds.insert(key.clone(), Hold::opening(1));
                let other = match writer {
                    Writer::RebuildPid | Writer::WriterPid => {
                        let other = OtherProcess::start();
                        let lock = if matches!(writer, Writer::RebuildPid) { REBUILD_LOCK_FILE } else { WRITER_LOCK_FILE };
                        other.holds(&root, lock);
                        Some(other)
                    }
                    Writer::PriorBuild => {
                        let mut state = shared.lock();
                        state.building.insert(key.clone());
                        state.queue.enqueue(JobKind::Seed, &key.root, None, &[]).unwrap();
                        None
                    }
                };

                assert_eq!(open_job(&shared, &key.root, None, None, None), Ok(()), "{name}");
                assert!(matches!(shared.lock().holds[&key].phase, HoldPhase::Foreign { .. }), "{name}");
                use crate::LayerState;
                let expected = match writer {
                    _ if finished => LayerState::Built,
                    Writer::PriorBuild => LayerState::Queued,
                    Writer::RebuildPid => LayerState::Waiting {
                        message: format!("a rebuild of {} is under way", key.root),
                    },
                    Writer::WriterPid => {
                        let holder = read_writer_lock(&root, WRITER_LOCK_FILE).unwrap();
                        let path = database_path(&root).with_file_name(WRITER_LOCK_FILE);
                        LayerState::Waiting {
                            message: ::host_lock::writer::writer_lock_held_message(Some(&holder), &path),
                        }
                    }
                };
                assert_eq!(super::super::layer_state_of::layer_state_of(&shared, &key.root, None),
                    Ok(Some(expected)), "{name}");
                if finished {
                    assert!(!shared.lock().layer_builds_owed.contains(&key), "{name}");
                    return;
                }
                super::super::poll_tick::poll_tick(&shared, Instant::now());
                {
                    let state = shared.lock();
                    assert!(matches!(state.holds.get(&key).map(|hold| &hold.phase),
                        Some(HoldPhase::Foreign { .. })), "{name}");
                    assert!(!state.queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == key.root), "{name}");
                }
                drop(other);
                if matches!(writer, Writer::PriorBuild) {
                    let mut state = shared.lock();
                    let seed = state.queue.lease_next().unwrap();
                    state.queue.complete(&seed.id).unwrap();
                    state.building.remove(&key);
                    drop(state);
                    assert_eq!(super::super::layer_state_of::layer_state_of(&shared, &key.root, None),
                        Ok(Some(LayerState::Waiting {
                            message: format!("an earlier build of {} is under way", key.root),
                        })), "{name}");
                }
                let next_try = match shared.lock().holds[&key].phase {
                    HoldPhase::Foreign { next_try } => next_try,
                    ref phase => panic!("{name}: expected Foreign, got {phase:?}"),
                };
                super::super::poll_tick::poll_tick(&shared, next_try);
                {
                    let state = shared.lock();
                    assert!(matches!(state.holds[&key].phase, HoldPhase::Opening), "{name}");
                    assert_eq!(state.queue.state().waiting.iter().filter(|job| job.kind == JobKind::Open && job.root == key.root).count(), 1, "{name}");
                }
                let open = shared.lock().queue.lease_next().unwrap();
                drop(root);
                assert!(matches!(open_job(&shared, &key.root, None, None, None), Err(WatchSyncError::Failed(_))), "{name}");
                shared.lock().queue.complete(&open.id).unwrap();
                assert!(!shared.lock().layer_builds_owed.contains(&key), "{name}");
                for _ in 0..2 {
                    super::super::poll_tick::poll_tick(&shared, Instant::now());
                    assert!(!shared.lock().queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == key.root), "{name}");
                }
            });
            if result.is_err() {
                failed.push(name);
            }
        }
        assert!(failed.is_empty(), "failed cases: {failed:?}");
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

    #[test]
    fn a_gone_index_marked_for_dropping_fails_without_recreating_its_folder() {
        let (shared, _) = idle_shared("open-gone-marked");
        let root = indexed_repo("open-gone-marked-index");
        let key = default_key(std::fs::canonicalize(&*root).unwrap().to_string_lossy());
        let base = repo("open-gone-marked-base");
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Index),
            base: Some(base.to_string_lossy().into_owned()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        let marker = crate::registry::drop_marker(&shared.options.state_dir, std::path::Path::new(&key.root));
        std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
        std::fs::write(&marker, "").unwrap();
        drop(root);

        assert_eq!(
            crate::registry::project_layer_of(&shared.options.state_dir, std::path::Path::new(&key.root)).map(|l| l.kind),
            Some(ProjectKind::Index)
        );
        let message = format!("{} is gone", key.root);
        assert_eq!(open_job(&shared, &key.root, None, None, None), Err(WatchSyncError::Failed(message)));
        assert!(!std::path::Path::new(&key.root).exists());
        assert!(!shared.lock().building.contains(&key));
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
