// codechi:test zit
use super::builder_test_support::{idle_shared, repo};
use super::hold_key::HoldKey;
use super::queue_cold_build::enqueue_cold_build;
use super::remove_index_root::remove_index_root;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn zit_uninit_never_removes_under_a_live_handle() {
        use std::sync::Arc;
        use std::time::Instant;

        use super::super::builder_test_support::{default_key, indexed_repo, LIMIT};
        use super::super::finish_job::finish_job;
        use super::super::hold::Hold;
        use super::super::hold_phase::HoldPhase;
        use super::super::store_use::StoreUse;
        use crate::folder::read_writer_lock_in;
        use ::host_lock::writer::{try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
        use ::store::{location::database_path, Store};

        let mut failed = Vec::new();
        for name in ["live-handle", "direct-open", "untracked-handle", "close-failure", "closing-hold", "stopping", "stopping-without-hold", "ours-without-hold", "taken-by-uninit", "stop-during-release", "refused-under-unowned-hold"] {
            let result = std::panic::catch_unwind(|| {
                let root = indexed_repo(&format!("uninit-{name}"));
                let key_root = root.canonicalize().unwrap().to_string_lossy().into_owned();
                let key = default_key(&key_root);
                let (shared, _) = idle_shared(&format!("uninit-{name}"));
                let mut hold = Hold::opening(1);
                let mut untracked = None;
                if matches!(name, "live-handle" | "direct-open" | "untracked-handle" | "close-failure" | "stop-during-release") {
                    let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                    assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                    hold.phase = HoldPhase::Held;
                    hold.owner = true;
                    let store = Arc::new(Store::open_writer(&database_path(&root)).unwrap());
                    if name == "untracked-handle" {
                        untracked = Some(Arc::clone(&store));
                    }
                    hold.store = Some(store);
                } else if name != "refused-under-unowned-hold" {
                    hold.closed = true;
                }
                {
                    let mut state = shared.lock();
                    if matches!(name, "stopping-without-hold" | "ours-without-hold") {
                        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                    } else if name != "taken-by-uninit" {
                        state.holds.insert(key.clone(), hold);
                    }
                    state.stopping = matches!(name, "stopping" | "stopping-without-hold");
                }
                match name {
                    "live-handle" => {
                        let usage = StoreUse::take(&shared, &key, "a sibling's seed read").unwrap();
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                            if m.contains(&format!("PID {} (a sibling's seed read mode", std::process::id()))),
                            "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert_eq!(
                            read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid),
                            Some(std::process::id()),
                            "{name}: writer lock changed"
                        );
                        {
                            let state = shared.lock();
                            let hold = state.holds.get(&key).expect("live-handle: hold must remain");
                            assert_eq!(hold.phase, HoldPhase::Held, "{name}: hold phase changed");
                            assert!(hold.store.is_some(), "{name}: held store was dropped");
                        }
                        drop(usage);
                    }
                    "direct-open" => {
                        let open = crate::folder::LiveHandle::open(&database_path(&root), "a layer catch-up read");
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                            if m.contains(&format!("PID {} (a layer catch-up read mode", std::process::id()))),
                            "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert_eq!(
                            read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid),
                            Some(std::process::id()),
                            "{name}: writer lock changed"
                        );
                        {
                            let state = shared.lock();
                            let hold = state.holds.get(&key).expect("direct-open: hold must remain");
                            assert_eq!(hold.phase, HoldPhase::Held, "{name}: hold phase changed");
                            assert!(hold.store.is_some(), "{name}: held store was dropped");
                        }
                        drop(open);
                    }
                    "untracked-handle" => {
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                            if m.contains("an unrecorded handle") && m.contains(&format!("PID {}", std::process::id()))),
                            "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert_eq!(
                            read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid),
                            Some(std::process::id()),
                            "{name}: writer lock changed"
                        );
                        {
                            let state = shared.lock();
                            let hold = state.holds.get(&key).expect("untracked-handle: hold must be retaken");
                            assert_eq!(hold.phase, HoldPhase::Opening, "{name}: hold is not opening");
                            assert!(
                                state.queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == key.root),
                                "{name}: open not queued"
                            );
                        }
                        drop(untracked);
                    }
                    "close-failure" => {
                        let _fail = ::store::test_seams::fail_close_at(&database_path(&root));
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::Failed(m))
                            if m.contains("could not close the index of")
                                && m.contains(&key_root)
                                && m.contains("test seam: Store::close fails")), "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert_eq!(
                            read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid),
                            Some(std::process::id()),
                            "{name}: writer lock changed"
                        );
                        let state = shared.lock();
                        assert!(state.holds.contains_key(&key), "{name}: hold must be retaken");
                        assert!(
                            state.queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == key.root),
                            "{name}: open not queued"
                        );
                    }
                    "closing-hold" => {
                        let (started, finished, answer) = std::thread::scope(|scope| {
                            let removing = scope.spawn(|| remove_index_root(&shared, &key_root, None));
                            let deadline = Instant::now() + LIMIT;
                            let mut state = shared.lock();
                            while !state.building.contains(&key) && !removing.is_finished() && Instant::now() < deadline {
                                state = shared.wait(state, LIMIT);
                            }
                            let started = state.building.contains(&key);
                            let finished = removing.is_finished();
                            state.holds.remove(&key);
                            drop(state);
                            shared.notify();
                            (started, finished, removing.join())
                        });
                        assert!(started, "{name}: remover did not start");
                        assert!(!finished, "{name}: remover did not wait");
                        let answer = answer.unwrap();
                        assert_eq!(answer, Ok(crate::RemoveAnswer { removed: true, ..Default::default() }), "{name}");
                        assert!(!database_path(&root).exists(), "{name}: store remains");
                    }
                    "stop-during-release" => {
                        let job = {
                            let mut state = shared.lock();
                            state.queue.enqueue(JobKind::Sync, &key_root, None, &[]).unwrap();
                            state.queue.lease_next().unwrap()
                        };
                        let removing = {
                            let (shared, key_root) = (shared.clone(), key_root.clone());
                            std::thread::spawn(move || remove_index_root(&shared, &key_root, None))
                        };
                        let deadline = Instant::now() + LIMIT;
                        let mut state = shared.lock();
                        while !state.holds.get(&key).is_some_and(|hold| hold.closed)
                            && !removing.is_finished()
                            && Instant::now() < deadline
                        {
                            state = shared.wait(state, deadline.saturating_duration_since(Instant::now()));
                        }
                        let closed = state.holds.get(&key).is_some_and(|hold| hold.closed);
                        let finished = removing.is_finished();
                        state.stopping = true;
                        let _ = finish_job(&mut state, &job, Ok(None), None);
                        drop(state);
                        shared.notify();
                        let answer = removing.join().unwrap();
                        assert!(closed, "{name}: hold was not closed while the job ran");
                        assert!(!finished, "{name}: remover did not wait for the job");
                        assert_eq!(answer, Err(WatchSyncError::Failed("the index builder is stopping".into())), "{name}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        let state = shared.lock();
                        assert!(!state.layer_builds_owed.contains(&key), "{name}: open owed");
                        assert!(!state.holds.get(&key).is_some_and(|hold| hold.phase == HoldPhase::Opening), "{name}: opening hold reinserted");
                    }
                    "stopping" => {
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert_eq!(answer, Err(WatchSyncError::Failed("the index builder is stopping".into())), "{name}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                    }
                    "stopping-without-hold" | "ours-without-hold" => {
                        let open = (name == "ours-without-hold").then(|| {
                            crate::folder::LiveHandle::open(&database_path(&root), "a sibling's seed checkpoint")
                        });
                        let answer = remove_index_root(&shared, &key_root, None);
                        let writer = read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid);
                        if name == "stopping-without-hold" {
                            assert_eq!(answer, Err(WatchSyncError::Failed("the index builder is stopping".into())), "{name}");
                            assert_ne!(writer, Some(std::process::id()), "{name}: writer lock remains with nothing holding it");
                        } else {
                            assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                                if m.contains("a sibling's seed checkpoint")), "{name}: {answer:?}");
                            assert_eq!(writer, Some(std::process::id()), "{name}: the live checkpoint's writer lock was taken from it");
                        }
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert!(!shared.lock().holds.contains_key(&key), "{name}: hold remains");
                        drop(open);
                    }
                    "refused-under-unowned-hold" => {
                        assert!(read_writer_lock_in(&root, None, WRITER_LOCK_FILE).is_none(), "{name}: writer exists before uninit");
                        let open = crate::folder::LiveHandle::open(&database_path(&root), "a layer catch-up read");
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                            if m.contains(&format!("PID {} (a layer catch-up read mode", std::process::id()))), "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert!(!read_writer_lock_in(&root, None, WRITER_LOCK_FILE).is_some_and(|writer| writer.mode == "uninit"),
                            "{name}: uninit writer lock remains after refusal");
                        drop(open);
                        let taken = try_acquire_writer_lock(&root, "index", WRITER_LOCK_FILE).unwrap();
                        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                        assert_eq!(read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|writer| writer.mode), Some("index".into()), "{name}: index writer mode");
                    }
                    "taken-by-uninit" => {
                        let open = crate::folder::LiveHandle::open(&database_path(&root), "a layer currency read");
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                            if m.contains("a layer currency read")), "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        assert_ne!(
                            read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid),
                            Some(std::process::id()),
                            "{name}: the writer lock uninit took remains after its refusal"
                        );
                        drop(open);
                    }
                    _ => unreachable!(),
                }
            });
            if result.is_err() {
                failed.push(name);
            }
            eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }

    #[test]
    fn zit_uninit_leaves_nothing_behind() {
        use std::sync::Arc;

        use super::super::builder_test_support::{default_key, indexed_repo};
        use super::super::hold::Hold;
        use super::super::hold_phase::HoldPhase;
        use crate::folder::lock_path_in;
        use crate::registry::registered_project_of;
        use ::host_lock::writer::{try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
        use ::store::{location::{database_path, index_dir_in}, Store};

        let mut failed = Vec::new();
        for name in [
            "stale-rebuild-pid",
            "owed-open",
            "held-live-wal",
            #[cfg(unix)]
            "symlinked-folder",
            #[cfg(unix)]
            "held-linked-folder",
            #[cfg(unix)]
            "held-linked-untracked",
        ] {
            let result = std::panic::catch_unwind(|| {
                let root = indexed_repo(&format!("uninit-{name}"));
                let key_root = root.canonicalize().unwrap().to_string_lossy().into_owned();
                let key = default_key(&key_root);
                let (shared, _) = idle_shared(&format!("uninit-{name}"));
                match name {
                    "stale-rebuild-pid" => {
                        register_project(&shared.options.state_dir, &root, &RegisterOptions::default()).unwrap();
                        std::fs::write(
                            lock_path_in(&root, None, REBUILD_LOCK_FILE),
                            format!("{{\"pid\":{},\"mode\":\"rebuild\"}}", ::shared::test_pids::dead_pid()),
                        ).unwrap();
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert_eq!(answer, Ok(crate::RemoveAnswer { removed: true, ..Default::default() }), "{name}");
                        assert!(!index_dir_in(&root, None).exists(), "{name}: index folder remains");
                        assert!(registered_project_of(&shared.options.state_dir, &root).is_none(), "{name}: registration remains");
                    }
                    "owed-open" => {
                        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                        let mut hold = Hold::opening(1);
                        hold.phase = HoldPhase::Held;
                        hold.owner = true;
                        hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
                        {
                            let mut state = shared.lock();
                            state.holds.insert(key.clone(), hold);
                            state.layer_builds_owed.insert(key.clone());
                        }
                        let answer = remove_index_root(&shared, &key_root, None);
                        {
                            let state = shared.lock();
                            assert!(!state.holds.contains_key(&key), "{name}: hold remains");
                            assert!(
                                !state.queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == key.root),
                                "{name}: open remains queued"
                            );
                        }
                        assert_eq!(answer, Ok(crate::RemoveAnswer { removed: true, ..Default::default() }), "{name}");
                    }
                    "held-live-wal" => {
                        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                        let store = Store::open_writer(&database_path(&root)).unwrap();
                        store.set_metadata("held-live-wal", "written", 1).unwrap();
                        assert!(std::fs::metadata(index_dir_in(&root, None).join("ccting.db-wal")).unwrap().len() > 0, "{name}: WAL is empty");
                        let mut hold = Hold::opening(1);
                        hold.phase = HoldPhase::Held;
                        hold.owner = true;
                        hold.store = Some(Arc::new(store));
                        shared.lock().holds.insert(key.clone(), hold);
                        std::fs::write(
                            lock_path_in(&root, None, REBUILD_LOCK_FILE),
                            format!("{{\"pid\":{},\"mode\":\"rebuild\"}}", ::shared::test_pids::dead_pid()),
                        ).unwrap();
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert_eq!(answer, Ok(crate::RemoveAnswer { removed: true, ..Default::default() }), "{name}");
                        assert!(!index_dir_in(&root, None).exists(), "{name}: index folder remains");
                    }
                    #[cfg(unix)]
                    "held-linked-untracked" => {
                        let target = ::repo_state::git::temp_dir(&format!("uninit-{name}-target"));
                        let index = index_dir_in(&root, None);
                        std::fs::remove_dir(&*target).unwrap();
                        std::fs::rename(&index, &*target).unwrap();
                        std::os::unix::fs::symlink(&*target, &index).unwrap();
                        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                        let store = Arc::new(Store::open_writer(&database_path(&root)).unwrap());
                        let untracked = Arc::clone(&store);
                        let mut hold = Hold::opening(1);
                        hold.phase = HoldPhase::Held;
                        hold.owner = true;
                        hold.store = Some(store);
                        shared.lock().holds.insert(key.clone(), hold);
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m)) if m.contains("an unrecorded handle")),
                            "{name}: {answer:?}");
                        assert!(std::fs::symlink_metadata(&index).unwrap().file_type().is_symlink(), "{name}: link removed");
                        assert_eq!(
                            crate::folder::read_writer_lock_in(&root, None, WRITER_LOCK_FILE).map(|w| w.pid),
                            Some(std::process::id()),
                            "{name}: the target's writer lock was let go while a handle is open"
                        );
                        drop(untracked);
                    }
                    #[cfg(unix)]
                    "held-linked-folder" => {
                        let target = ::repo_state::git::temp_dir(&format!("uninit-{name}-target"));
                        let index = index_dir_in(&root, None);
                        std::fs::remove_dir(&*target).unwrap();
                        std::fs::rename(&index, &*target).unwrap();
                        std::os::unix::fs::symlink(&*target, &index).unwrap();
                        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                        let mut hold = Hold::opening(1);
                        hold.phase = HoldPhase::Held;
                        hold.owner = true;
                        hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
                        shared.lock().holds.insert(key.clone(), hold);
                        let entries = || {
                            let mut entries: Vec<_> = std::fs::read_dir(&*target).unwrap()
                                .map(|entry| entry.unwrap())
                                .filter(|entry| {
                                    let name = entry.file_name();
                                    name != WRITER_LOCK_FILE && name != "ccting.db-wal" && name != "ccting.db-shm"
                                })
                                .map(|entry| {
                                    let bytes = if entry.file_name() == "ccting.db" {
                                        assert!(entry.metadata().unwrap().len() > 0, "{name}: target store emptied");
                                        assert!(Store::open_reader(&entry.path()).is_ok(), "{name}: target store no longer opens");
                                        Vec::new()
                                    } else {
                                        std::fs::read(entry.path()).unwrap()
                                    };
                                    (entry.file_name(), bytes)
                                })
                                .collect();
                            entries.sort();
                            entries
                        };
                        let before = entries();
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert_eq!(answer, Ok(crate::RemoveAnswer {
                            removed: true,
                            kept: vec![],
                            kept_reasons: Default::default(),
                            unlinked: vec![".ccting".into()],
                        }), "{name}");
                        assert_eq!(std::fs::symlink_metadata(&index).unwrap_err().kind(), std::io::ErrorKind::NotFound, "{name}: link remains");
                        assert_eq!(std::fs::symlink_metadata(target.join(WRITER_LOCK_FILE)).unwrap_err().kind(), std::io::ErrorKind::NotFound, "{name}: writer lock remains in target");
                        assert_eq!(entries(), before, "{name}: target entries or bytes changed");
                    }
                    #[cfg(unix)]
                    "symlinked-folder" => {
                        let target = ::repo_state::git::temp_dir(&format!("uninit-{name}-target"));
                        let index = index_dir_in(&root, None);
                        std::fs::remove_dir(&*target).unwrap();
                        std::fs::rename(&index, &*target).unwrap();
                        std::os::unix::fs::symlink(&*target, &index).unwrap();
                        let target_db = target.join(database_path(&root).file_name().unwrap());
                        let before_db = std::fs::read(&target_db).unwrap();
                        let entries = || {
                            let mut names: Vec<_> = std::fs::read_dir(&*target).unwrap()
                                .map(|entry| entry.unwrap().file_name()).collect();
                            names.sort();
                            names
                        };
                        let before_entries = entries();
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert_eq!(answer, Ok(crate::RemoveAnswer {
                            removed: true,
                            kept: vec![],
                            kept_reasons: Default::default(),
                            unlinked: vec![".ccting".into()],
                        }), "{name}");
                        assert_eq!(std::fs::symlink_metadata(&index).unwrap_err().kind(), std::io::ErrorKind::NotFound, "{name}: link remains");
                        assert_eq!(std::fs::read(&target_db).unwrap(), before_db, "{name}: target database changed");
                        assert_eq!(entries(), before_entries, "{name}: target entries changed");
                    }
                    _ => unreachable!(),
                }
            });
            if result.is_err() {
                failed.push(name);
            }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }

    #[test]
    fn zit_a_root_whose_build_waits_in_the_queue_is_not_held() {
        let base = repo("remove-queued-base");
        for (name, overlay) in [("remove-queued-cold", false), ("remove-queued-layer", true)] {
            let (shared, _recorded) = idle_shared(name);
            let dir = repo(name);
            let root = dir.canonicalize().unwrap();
            let key = HoldKey::of(&root, None);
            if overlay {
                let opts = RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base.to_string_lossy().into_owned()),
                    ..Default::default()
                };
                register_project(&shared.options.state_dir, &root, &opts).unwrap();
                shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
            } else {
                enqueue_cold_build(&mut shared.lock(), &key, true).unwrap();
            }
            let answer = remove_index_root(&shared, &key.root, None);
            assert!(matches!(answer, Err(WatchSyncError::NotHeld(_))), "{name}: {answer:?}");
            assert!(root.join("src/a.rs").exists(), "{name}");
        }
    }
}
