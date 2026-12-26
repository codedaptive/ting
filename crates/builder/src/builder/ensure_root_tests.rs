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
    use super::super::builder_test_support::idle_shared_with;
    use ::repo_state::git::temp_dir;
    use std::path::Path;
    use std::sync::Arc;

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
        let refusal = format!("Refusing to operate on sensitive directory: {path}");
        let unbuilt = UnbuiltDirectory { root: path.clone(), unsafe_reason: Some(refusal) };
        assert_eq!(ensure_root(&shared, &path, None), EnsureOutcome::NoIndex { unbuilt: Some(unbuilt) });
        std::fs::write(sensitive.join("id_rsa"), "key").unwrap();
        let file = format!("{path}/id_rsa");
        let refusal = format!("Refusing to operate on sensitive directory: {file}");
        let unbuilt = UnbuiltDirectory { root: file.clone(), unsafe_reason: Some(refusal) };
        assert_eq!(ensure_root(&shared, &file, None), EnsureOutcome::NoIndex { unbuilt: Some(unbuilt) });
        let state = shared.lock();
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
        assert_eq!(ensure_root(&service.shared, &key(&root.join("nowhere")), None), EnsureOutcome::NoIndex { unbuilt: None });
        assert_eq!(ensure_root(&service.shared, &key(&root.join("src/a.rs")), None), EnsureOutcome::NoIndex { unbuilt: None });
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
