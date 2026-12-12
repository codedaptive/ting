// codechi:test rit
use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::builder_test_support::idle_shared;
use super::seed_job_with::seed_job_with;
use super::service_shared::ServiceShared;
use crate::registry::RegisterOptions;
use crate::seed::{SeedError, SeedMethod, SeedResult};
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;

fn job(source: Option<&str>, target: &str) -> QueuedJob {
    QueuedJob {
        id: "seed".into(), kind: JobKind::Seed, root: target.into(), folder: None, paths: vec![],
        also_roots: source.into_iter().map(str::to_string).collect(), attempt: 0, not_before_ms: 0,
        size: crate::BuildSize::Large,
    }
}

fn cleared(shared: &ServiceShared, target: &str) {
    let state = shared.lock();
    assert!(!state.building.contains(&default_key(target)));
    assert!(state.failed_builds.is_empty());
}

mod integration {
    use super::*;

    #[test]
    fn zit_copy_registers_nonce_and_common_dir_logs_and_clears_building() {
        let (shared, recorded) = idle_shared("seed-job-copy");
        shared.lock().building.insert(default_key("/t"));
        let mut registration = None;
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |source, target, store| {
            assert_eq!(source, Path::new("/s"));
            assert_eq!(target, Path::new("/t"));
            assert!(store.is_none());
            assert!(shared.state.try_lock().is_ok(), "seed runs without the service lock");
            Ok(SeedResult { method: SeedMethod::Copy, nonce: "n1".into() })
        }, |target, options| {
            registration = Some((target.to_path_buf(), options.clone()));
            Ok(())
        }, |target| {
            assert_eq!(target, Path::new("/t"));
            Some(PathBuf::from("/common"))
        });
        assert_eq!(result, Ok(()));
        assert_eq!(registration, Some((PathBuf::from("/t"), RegisterOptions {
            seeded: true, common_dir: Some("/common".into()), seed_nonce: Some("n1".into()),
            ..RegisterOptions::default()
        })));
        assert_eq!(recorded.logs.all(), vec!["Seeded the index of /t from /s (copy)."]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_clone_is_named_in_the_success_log() {
        let (shared, recorded) = idle_shared("seed-job-clone");
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Ok(SeedResult { method: SeedMethod::Clone, nonce: "n1".into() })
        }, |_, _| Ok(()), |_| None);
        assert_eq!(result, Ok(()));
        assert_eq!(recorded.logs.all(), vec!["Seeded the index of /t from /s (clone)."]);
    }

    #[test]
    fn zit_seed_error_is_logged_once_without_registering_or_remembering_a_failed_build() {
        let (shared, recorded) = idle_shared("seed-job-failed");
        shared.lock().building.insert(default_key("/t"));
        let registered = Cell::new(false);
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Err(SeedError::SourceBusy("x".into()))
        }, |_, _| { registered.set(true); Ok(()) }, |_| None);
        assert_eq!(result, Err(WatchSyncError::Failed("seed source busy: x".into())));
        assert!(!registered.get());
        assert_eq!(recorded.logs.all(), vec!["Could not seed /t from /s: seed source busy: x"]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_registration_error_is_logged_once_and_building_is_cleared() {
        let (shared, recorded) = idle_shared("seed-job-registration-error");
        shared.lock().building.insert(default_key("/t"));
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Ok(SeedResult { method: SeedMethod::Copy, nonce: "n1".into() })
        }, |_, _| Err(std::io::Error::other("registry unavailable")), |_| None);
        assert_eq!(result, Err(WatchSyncError::Failed("registering the seeded index of /t: registry unavailable".into())));
        assert_eq!(
            recorded.logs.all(),
            vec!["Could not seed /t from /s: registering the seeded index of /t: registry unavailable"]
        );
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_missing_source_refuses_before_seed_and_clears_building() {
        let (shared, recorded) = idle_shared("seed-job-no-source");
        shared.lock().building.insert(default_key("/t"));
        let result = seed_job_with(&shared, &job(None, "/t"), |_, _, _| panic!("seed called"),
            |_, _| panic!("register called"), |_| panic!("common_dir called"));
        assert_eq!(result, Err(WatchSyncError::Failed("a seed job names no source".into())));
        assert_eq!(recorded.logs.all(), vec!["Could not seed /t: a seed job names no source"]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_a_target_that_already_has_an_index_fails_without_a_log() {
        let (shared, recorded) = idle_shared("seed-job-target-taken");
        shared.lock().building.insert(default_key("/t"));
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Err(SeedError::TargetTaken(PathBuf::from("/t")))
        }, |_, _| panic!("register called"), |_| None);
        assert_eq!(result, Err(WatchSyncError::Failed("/t already has an index".into())));
        assert!(recorded.logs.all().is_empty(), "logged: {:?}", recorded.logs.all());
        cleared(&shared, "/t");
    }
}
