// codechi:test rit
mod integration {
    use super::super::builder_test_support::default_key;
    use super::super::builder_test_support::{idle_shared, idle_shared_with, OtherProcess, LONG};
    use super::super::discard_abandoned_root::discard_abandoned_root;
    use super::super::finish_job::finish_job;
    use super::super::queue_seed::queue_seed;
    use super::super::seed_worktree::seed_worktree;
    use super::super::{SeedOutcome, REBUILD_IN_PROGRESS_MESSAGE};
    use ::host_lock::writer::REBUILD_LOCK_FILE;
    use std::time::{Duration, Instant};
    use ::watch_sync::WatchSyncError;
    use ::repo_state::git::temp_dir;
    use ::store::location::database_path;
    use ::store::Store;

    fn canonical(path: &std::path::Path) -> String {
        std::fs::canonicalize(path).unwrap().to_string_lossy().into_owned()
    }

    #[test]
    fn zit_seed_worktree_waiting_on_a_discard_answers_by_the_queued_job() {
        for (name, fails) in [("seeded", false), ("failed", true)] {
            let tree = temp_dir(&format!("seed-discard-handoff-{name}"));
            let home = tree.join("home");
            let source = tree.join("source");
            let target = tree.join("target");
            std::fs::create_dir(&home).unwrap();
            std::fs::create_dir(&source).unwrap();
            std::fs::write(source.join("file.rs"), "fn fixture() {}\n").unwrap();
            for args in [
                vec!["init", "-q"],
                vec!["add", "."],
                vec!["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-q", "-m", "fixture"],
                vec!["worktree", "add", "-q", "--detach", target.to_str().unwrap()],
            ] {
                assert!(std::process::Command::new("git").current_dir(&source).env("HOME", &home)
                    .env("GIT_CONFIG_NOSYSTEM", "1").args(args).status().unwrap().success(), "{name}");
            }
            index(&source);
            let db = database_path(&target);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(db, []).unwrap();
            let lock = ::host_lock::writer::writer_pid_path(&target, ::host_lock::writer::REBUILD_LOCK_FILE);
            std::fs::write(lock, format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", ::shared::test_pids::dead_pid())).unwrap();
            let (shared, _) = idle_shared_with(name, |options| {
                options.home = Some(home.to_path_buf());
                options.env = std::sync::Arc::new(|_: &str| None);
            });
            let key = canonical(&target);
            let mut guard = discard_abandoned_root(&shared, &target, None).expect("discard succeeds");
            let id = queue_seed(&shared, &mut guard, &default_key(&key), &source).unwrap();
            drop(guard);
            let waiter_shared = shared.clone();
            let thread_target = target.clone();
            let waiter = std::thread::spawn(move || seed_worktree(&waiter_shared, &thread_target, None));
            let deadline = Instant::now() + LONG;
            let mut state = shared.lock();
            while state.waiters.get(&id).copied().unwrap_or(0) < 1 {
                let now = Instant::now();
                assert!(now < deadline, "{name}: waiter did not register for {id}");
                state = shared.wait(state, (deadline - now).min(Duration::from_secs(1)));
            }
            if !fails {
                index(&target);
            }
            let job = state.queue.lease(crate::Runner::Second).expect("queued seed");
            assert_eq!(job.id, id);
            state.building.remove(&default_key(&key));
            let job_outcome = if fails {
                Err(WatchSyncError::Failed("the copy failed".into()))
            } else {
                Ok(None)
            };
            finish_job(&mut state, &job, job_outcome);
            shared.notify();
            drop(state);
            let expected = if fails {
                SeedOutcome::Failed { message: "the copy failed".into() }
            } else {
                SeedOutcome::AlreadyIndexed { root: key }
            };
            assert_eq!(waiter.join().unwrap(), expected, "{name}");
        }
    }

    #[test]
    fn zit_seed_worktree_answers_already_indexed_for_a_cut_short_index() {
        let tree = temp_dir("seed-cut-short");
        let home = tree.join("home");
        let source = tree.join("source");
        let target = tree.join("target");
        std::fs::create_dir(&home).unwrap();
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("file.rs"), "fn fixture() {}\n").unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["add", "."],
            vec!["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-q", "-m", "fixture"],
            vec!["worktree", "add", "-q", "--detach", target.to_str().unwrap()],
        ] {
            assert!(std::process::Command::new("git").current_dir(&source).env("HOME", &home)
                .env("GIT_CONFIG_NOSYSTEM", "1").args(args).status().unwrap().success());
        }
        index(&source);
        let db = database_path(&target);
        let store = Store::open_writer(&db).unwrap();
        store.set_metadata(::index::INDEX_STATE_KEY, "indexing", 1).unwrap();
        store.close().unwrap();
        let lock = ::host_lock::writer::writer_pid_path(&target, ::host_lock::writer::REBUILD_LOCK_FILE);
        std::fs::write(lock, format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", ::shared::test_pids::dead_pid())).unwrap();
        let (service, recorded) = super::super::builder_test_support::service_with("cut short", |options| {
            options.home = Some(home.to_path_buf());
            options.env = std::sync::Arc::new(|_: &str| None);
        });
        let outcome = seed_worktree(&service.shared, &target, None);
        assert_eq!(outcome, SeedOutcome::AlreadyIndexed { root: canonical(&target) });
        let state = Store::open_reader(&db).unwrap().metadata(::index::INDEX_STATE_KEY).unwrap();
        assert_eq!(state.as_deref(), Some("indexing"), "the cut-short index is kept as it was");
        assert!(!recorded.jobs.all().iter().any(|line| line.contains(" job start seed ")), "a seed job started");
    }

    #[test]
    fn zit_a_path_that_is_not_a_folder_has_no_sibling_and_queues_nothing() {
        let dir = temp_dir("seed-worktree-not-a-folder");
        let file = dir.join("file.rs");
        std::fs::write(&file, "fn f() {}\n").unwrap();
        let missing = dir.join("missing");
        let shared = idle_shared("seed-worktree-not-a-folder").0;
        for path in [&file, &missing] {
            assert_eq!(seed_worktree(&shared, path, None), SeedOutcome::NoSibling, "{}", path.display());
            let state = shared.lock();
            let queue = state.queue.state();
            assert!(queue.waiting.is_empty());
            assert!(queue.running.is_empty());
            assert!(state.building.is_empty());
        }
    }

    fn index(dir: &std::path::Path) {
        let store = Store::open_writer(&database_path(dir)).unwrap();
        store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        store.close().unwrap();
    }

    #[test]
    fn zit_an_indexed_folder_outside_git_is_already_indexed() {
        let dir = temp_dir("seed-worktree-indexed");
        index(&dir);
        let shared = idle_shared("seed-worktree-indexed").0;
        assert_eq!(seed_worktree(&shared, &dir, None), SeedOutcome::AlreadyIndexed { root: canonical(&dir) });
        assert!(shared.lock().queue.state().waiting.is_empty());
    }

    #[test]
    fn zit_an_indexed_folder_a_rebuild_holds_fails_with_the_rebuild_message() {
        let dir = temp_dir("seed-worktree-rebuilt");
        index(&dir);
        let other = OtherProcess::start();
        other.holds(&dir, REBUILD_LOCK_FILE);
        let shared = idle_shared("seed-worktree-rebuilt").0;
        let outcome = seed_worktree(&shared, &dir, None);
        assert_eq!(outcome, SeedOutcome::Failed { message: REBUILD_IN_PROGRESS_MESSAGE.into() });
    }

    #[test]
    fn zit_a_folder_outside_git_without_an_index_has_no_sibling_and_queues_nothing() {
        let dir = temp_dir("seed-worktree-no-sibling");
        let shared = idle_shared("seed-worktree-no-sibling").0;
        assert_eq!(seed_worktree(&shared, &dir, None), SeedOutcome::NoSibling);
        let state = shared.lock();
        let queue = state.queue.state();
        assert!(queue.waiting.is_empty());
        assert!(queue.running.is_empty());
        assert!(state.building.is_empty());
    }
}
