// codechi:test rit
use super::builder_test_support::{indexed_repo, repo, service, OtherProcess};
use super::caught_up::caught_up;
use super::ensure_root::ensure_root;
use super::{EnsureOutcome, UnbuiltDirectory};
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use crate::JobKind;
use super::builder_test_support::default_key;

fn key(root: &std::path::Path) -> String {
    root.to_string_lossy().into_owned()
}

mod integration {
    use super::*;
    use super::super::builder_test_support::{idle_shared_with, service_with};
    use ::repo_state::git::temp_dir;
    use std::path::Path;
    use std::sync::Arc;

    #[test]
    fn zit_a_failed_cold_build_does_not_stop_a_seed_from_a_sibling() {
        for (name, indexed) in [("indexed", true), ("unindexed", false)] {
            let tree = temp_dir(&format!("ensure-failed-worktree-{name}"));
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
                    .env("XDG_CONFIG_HOME", &home).env("GIT_CONFIG_NOSYSTEM", "1")
                    .args(args).status().unwrap().success(), "{name}");
            }
            if indexed {
                let store = ::store::Store::open_writer(&::store::location::database_path(&source)).unwrap();
                ::index::index_repo(&source, &store, &::index::IndexOptions::default(), &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
                store.close().unwrap();
            }
            let (service, recorded) = service_with(name, |options| {
                options.home = Some(home.clone());
                options.env = Arc::new(|_: &str| None);
            });
            let target_key = key(&std::fs::canonicalize(&target).unwrap());
            service.shared.lock().failed_builds.insert(default_key(&target_key));
            let outcome = ensure_root(&service.shared, &target_key, None);
            if indexed {
                assert!(matches!(outcome, EnsureOutcome::Ready { ref root } | EnsureOutcome::Building { ref root } if root == &target_key), "{name}: {outcome:?}");
                recorded.jobs.wait_until(|lines| lines.iter().any(|line| line.contains(" job start seed ")));
                assert!(!recorded.jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
            } else {
                assert_eq!(outcome, EnsureOutcome::NoIndex { worktree: Some(target_key), unbuilt: None }, "{name}");
                assert!(recorded.jobs.all().is_empty(), "{name}: nothing started");
                let state = service.shared.lock();
                assert!(state.queue.state().waiting.is_empty(), "{name}: nothing queued");
                assert!(state.queue.state().running.is_empty(), "{name}: nothing running");
            }
        }
    }

    #[test]
    fn zit_a_sensitive_unindexed_root_under_a_rebuild_is_refused_not_building() {
        let home = temp_dir("ensure-sensitive-home");
        let sensitive = home.join(".ssh");
        std::fs::create_dir(&sensitive).unwrap();
        let (shared, recorded) = idle_shared_with("ensure-sensitive-rebuild", |options| {
            options.home = Some(home.to_path_buf());
            options.env = Arc::new(|_: &str| None);
        });
        let path = key(&std::fs::canonicalize(&sensitive).unwrap());
        let other = OtherProcess::start();
        other.holds(Path::new(&path), REBUILD_LOCK_FILE);
        let outcome = ensure_root(&shared, &path, None);
        let state = shared.lock();
        assert_eq!(outcome, EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(recorded.jobs.all().is_empty(), "nothing started");
        assert!(state.queue.state().waiting.is_empty(), "nothing queued");
        assert!(state.queue.state().running.is_empty(), "nothing running");
    }

    #[test]
    fn rit_a_fresh_repository_is_built_once_and_then_held_ready() {
        let root = repo("ensure-fresh-repo");
        let (service, recorded) = service("ensure-fresh");
        let path = key(&root);
        assert_eq!(ensure_root(&service.shared, &path, None), EnsureOutcome::Building { root: path.clone() });
        assert_eq!(ensure_root(&service.shared, &path, None), EnsureOutcome::Building { root: path.clone() }, "still building");
        recorded.jobs.wait_until(|lines| lines.iter().any(|l| l.contains("job end cold-build")));
        let ends: Vec<_> = recorded.jobs.all().into_iter().filter(|l| l.contains("job end cold-build")).collect();
        assert!(ends.iter().all(|l| l.ends_with(" ok")), "{ends:?}");
        let builds = recorded.jobs.all().iter().filter(|l| l.contains("job start cold-build")).count();
        assert_eq!(builds, 1, "a second ensure while it builds queues nothing");
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None, "the build let rebuild.pid go");

        assert_eq!(ensure_root(&service.shared, &key(&root.join("src")), None), EnsureOutcome::Ready { root: path.clone() });
        caught_up(&service.shared, &path, None);
        let writer = read_writer_lock(&root, WRITER_LOCK_FILE).expect("writer.pid is the builder's");
        assert_eq!((writer.pid, writer.mode.as_str(), writer.ready), (std::process::id(), "builder", Some(true)));
    }

    #[test]
    fn a_path_that_is_not_a_folder_answers_none() {
        let root = repo("ensure-missing-repo");
        let (service, recorded) = service("ensure-missing");
        assert_eq!(ensure_root(&service.shared, &key(&root.join("nowhere")), None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert_eq!(ensure_root(&service.shared, &key(&root.join("src/a.rs")), None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(recorded.jobs.all().is_empty(), "nothing was queued");
    }

    #[test]
    fn a_root_whose_build_failed_answers_none_and_is_not_built_again() {
        let root = repo("ensure-failed-repo");
        let (service, recorded) = service("ensure-failed");
        service.shared.lock().failed_builds.insert(default_key(key(&root)));
        assert_eq!(
            ensure_root(&service.shared, &key(&root.join("src/..")), None),
            EnsureOutcome::NoIndex {
                worktree: None,
                unbuilt: Some(UnbuiltDirectory { root: key(&root), unsafe_reason: None }),
            }
        );
        assert!(recorded.jobs.all().is_empty());
        assert!(service.shared.lock().queue.state().waiting.iter().all(|job| job.kind != JobKind::ColdBuild));
    }

    #[test]
    fn rit_a_rebuild_by_another_process_answers_building_and_queues_nothing() {
        let fresh = repo("ensure-rebuild-fresh");
        let indexed = indexed_repo("ensure-rebuild-indexed");
        let other = OtherProcess::start();
        let (service, _) = service("ensure-rebuild");
        other.holds(&fresh, REBUILD_LOCK_FILE);
        assert_eq!(ensure_root(&service.shared, &key(&fresh), None), EnsureOutcome::Building { root: key(&fresh) });
        other.holds(&indexed, REBUILD_LOCK_FILE);
        assert_eq!(ensure_root(&service.shared, &key(&indexed), None), EnsureOutcome::Building { root: key(&indexed) });
        let state = service.shared.lock();
        assert!(state.holds.is_empty() && state.building.is_empty(), "nothing held, nothing built");
    }
}
