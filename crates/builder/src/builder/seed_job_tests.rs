// codechi:test zit
use super::builder_test_support::idle_shared;
use super::builder_test_support::default_key;
use super::seed_job::seed_job;
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

#[test]
fn zit_missing_source_is_refused() {
    let (shared, _) = idle_shared("seed_job-missing-source");
    let job = QueuedJob {
        id: "seed".into(), kind: JobKind::Seed, root: "/t".into(), folder: None, paths: vec![],
        also_roots: vec![], attempt: 0, not_before_ms: 0, graph: None,
    };
    shared.lock().building.insert(default_key("/t"));
    assert_eq!(seed_job(&shared, &job), Err(WatchSyncError::Failed("a seed job names no source".into())));
    assert!(!shared.lock().building.contains(&default_key("/t")));
}

mod integration {
    use super::*;
    use super::super::builder_test_support::{idle_shared_with, indexed_repo, repo};
    use super::super::job_clock::JobClock;
    use super::super::job_deadline::job_deadline;
    use super::super::poll_deadlines::poll_deadlines;
    use super::super::service_shared::ServiceShared;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, OnceLock, Weak};
    use std::time::Duration;

    #[test]
    fn a_seed_that_ends_unstopped_ends_its_clock_and_clears_the_failure_only_once_it_takes_the_writer() {
        for (case, indexed, seeded) in [("seeded", true, true), ("no-source-index", false, false)] {
            let source = if indexed {
                indexed_repo(&format!("seed-job-clock-{case}-source"))
            } else {
                repo(&format!("seed-job-clock-{case}-source"))
            };
            let target = repo(&format!("seed-job-clock-{case}-target"));
            let (shared, _) = idle_shared(&format!("seed-job-clock-{case}"));
            let root = target.to_string_lossy().into_owned();
            let job = QueuedJob {
                id: "seed".into(), kind: JobKind::Seed, root: root.clone(), folder: None, paths: vec![],
                also_roots: vec![source.to_string_lossy().into_owned()], attempt: 0, not_before_ms: 0,
            };
            {
                let mut state = shared.lock();
                state.cancellations.insert("seed".into(), Arc::new(AtomicBool::new(false)));
                state.job_clocks.insert("seed".into(), JobClock {
                    kind: JobKind::Seed,
                    root: root.clone(),
                    started_ms: 0,
                    deadline: job_deadline(JobKind::Seed, &shared.options.timing),
                    ended: false,
                    stopped_ms: None,
                    stop: None,
                });
                state.layer_failures.insert(default_key(&root), "stopped".into());
            }
            assert_eq!(seed_job(&shared, &job).is_ok(), seeded, "{case}");
            poll_deadlines(&shared);
            let state = shared.lock();
            assert!(state.job_clocks["seed"].ended, "{case}");
            assert_eq!(state.job_clocks["seed"].stop, None, "{case}");
            assert!(!state.cancelled("seed"), "{case}");
            assert_eq!(state.layer_failures.contains_key(&default_key(&root)), !seeded, "{case}");
        }
    }

    #[test]
    fn a_stop_stamped_before_the_seed_registers_stands_and_one_stamped_after_is_void() {
        let stop = "seed job stopped at its deadline of 50 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work";
        for (case, after, kept) in [("before", false, Some(stop)), ("after", true, None)] {
            let source = indexed_repo(&format!("seed-job-stamp-{case}-source"));
            let target = repo(&format!("seed-job-stamp-{case}-target"));
            let reach: Arc<OnceLock<Weak<ServiceShared>>> = Arc::new(OnceLock::new());
            let hook = reach.clone();
            let (shared, _) = idle_shared_with(&format!("seed-job-stamp-{case}"), |options| {
                options.timing.catch_up_deadline = Duration::from_millis(50);
                let inner = options.log.clone();
                options.log = Arc::new(move |line: &str| {
                    inner(line);
                    let seeded = line.starts_with("Seeded the index of");
                    if let Some(shared) = hook.get().and_then(Weak::upgrade).filter(|_| seeded) {
                        poll_deadlines(&shared);
                    }
                });
            });
            assert!(reach.set(Arc::downgrade(&shared)).is_ok(), "{case}");
            let root = target.to_string_lossy().into_owned();
            let job = QueuedJob {
                id: "seed".into(), kind: JobKind::Seed, root: root.clone(), folder: None, paths: vec![],
                also_roots: vec![source.to_string_lossy().into_owned()], attempt: 0, not_before_ms: 0,
            };
            {
                let mut state = shared.lock();
                state.cancellations.insert("seed".into(), Arc::new(AtomicBool::new(false)));
                state.job_clocks.insert("seed".into(), JobClock {
                    kind: JobKind::Seed,
                    root,
                    started_ms: 0,
                    deadline: job_deadline(JobKind::Seed, &shared.options.timing),
                    ended: false,
                    stopped_ms: None,
                    stop: None,
                });
            }
            if !after {
                poll_deadlines(&shared);
            }
            assert_eq!(seed_job(&shared, &job), Ok(()), "{case}");
            let state = shared.lock();
            assert_eq!(state.cancelled("seed"), !after, "{case}");
            assert!(state.job_clocks["seed"].ended, "{case}");
            assert_eq!(state.job_clocks["seed"].stop.as_deref(), kept, "{case}");
        }
    }
}
