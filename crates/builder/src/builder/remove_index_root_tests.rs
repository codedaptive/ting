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
        use super::super::hold::Hold;
        use super::super::hold_phase::HoldPhase;
        use super::super::store_use::StoreUse;
        use ::host_lock::writer::{try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
        use ::store::{location::database_path, Store};

        let mut failed = Vec::new();
        for name in ["live-handle", "closing-hold", "stopping"] {
            let result = std::panic::catch_unwind(|| {
                let root = indexed_repo(&format!("uninit-{name}"));
                let key_root = root.canonicalize().unwrap().to_string_lossy().into_owned();
                let key = default_key(&key_root);
                let (shared, _) = idle_shared(&format!("uninit-{name}"));
                let mut hold = Hold::opening(1);
                if name == "live-handle" {
                    let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
                    assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{name}: {taken:?}");
                    hold.phase = HoldPhase::Held;
                    hold.owner = true;
                    hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
                } else {
                    hold.closed = true;
                }
                {
                    let mut state = shared.lock();
                    state.holds.insert(key.clone(), hold);
                    state.stopping = name == "stopping";
                }
                match name {
                    "live-handle" => {
                        let usage = StoreUse::take(&shared, &key, "a sibling's seed read").unwrap();
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
                            if m.contains(&format!("PID {} (a sibling's seed read mode", std::process::id()))),
                            "{name}: {answer:?}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
                        drop(usage);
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
                    "stopping" => {
                        let answer = remove_index_root(&shared, &key_root, None);
                        assert_eq!(answer, Err(WatchSyncError::Failed("the index builder is stopping".into())), "{name}");
                        assert!(database_path(&root).exists(), "{name}: store removed");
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
            let root = repo(name).canonicalize().unwrap();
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
