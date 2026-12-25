// codechi:test rit
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::{has_node, idle_shared, idle_shared_with, node_id, repo, search_ids, write, OtherProcess};
use super::cold_build_job::{cold_build_job, job_with};
use super::job_clock::JobClock;
use super::job_deadline::job_deadline;
use super::poll_deadlines::poll_deadlines;
use crate::JobKind;
use ::index::COLD_BUILD_FILES_PER_BATCH;
use ::repo_state::git::temp_dir;
use ::host_lock::writer::{read_writer_lock, release_writer_lock, try_acquire_writer_lock, WriterAcquire};
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::store::location::database_path;
use ::store::location::search_index_file_path;
use ::store::StoreError;
use ::index::new_index_result;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;
use super::job_start::JobStart;
use super::{BuildProgress, BuilderPush, BuilderToServer};
use ::index::{IndexPhase, IndexProgress};

const JOB: &str = "job-1";

#[test]
fn zit_explicit_job_skips_only_a_finished_non_rebuild_target() {
    let finished = repo("cold-start-finished");
    ::store::Store::open_writer(&database_path(&finished)).unwrap()
        .finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
    let empty = repo("cold-start-empty");
    for (case, target, rebuild, calls, start) in [
        ("init", &finished, false, 0, Some(JobStart::AlreadyInitialized)),
        ("index", &finished, true, 1, None),
        ("empty", &empty, false, 1, None),
    ] {
        let (shared, _) = idle_shared(&format!("cold-start-{case}"));
        let root = target.to_string_lossy();
        {
            let mut state = shared.lock();
            state.explicit_builds.insert(default_key(&root));
            state.waiters.insert(JOB.into(), 1);
            if rebuild {
                state.rebuild_jobs.insert(JOB.into());
            }
        }
        let mut composed = 0;
        let result = job_with(&shared, JOB, &root, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed += 1;
            let mut result = new_index_result(0, 0.0);
            result.success = true;
            Ok(result)
        });
        assert_eq!(result, Ok(()), "{case}");
        assert_eq!(composed, calls, "{case}");
        assert_eq!(shared.lock().job_starts.get(JOB), start.as_ref(), "{case}");
    }
}

#[test]
fn rit_a_cold_build_indexes_the_root_and_lets_rebuild_pid_go() {
    let root = repo("cold-build-repo");
    let (shared, _) = idle_shared("cold-build");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(default_key(&key));
    assert_eq!(cold_build_job(&shared, JOB, &key, None), Ok(()));
    assert!(has_node(&root, "src/a.rs", "a"));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    let state = shared.lock();
    assert!(state.building.is_empty() && state.failed_builds.is_empty());
}

#[test]
fn rit_a_failed_build_is_remembered_so_ensure_answers_none() {
    let root = repo("cold-build-failed-repo");
    let (shared, _) = idle_shared("cold-build-failed");
    // A folder where the index file should be: the store cannot open it, so the build fails.
    std::fs::create_dir_all(database_path(&root)).unwrap();
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(default_key(&key));
    assert!(matches!(cold_build_job(&shared, JOB, &key, None), Err(WatchSyncError::Failed(_))));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    let state = shared.lock();
    assert!(state.building.is_empty() && state.failed_builds.contains(&default_key(&key)));
}

#[test]
fn rit_a_cold_build_rebuilds_the_search_sidecar_beside_the_index() {
    let root = repo("cold-build-search-repo");
    let (shared, recorded) = idle_shared("cold-build-search");
    let key = root.to_string_lossy().into_owned();
    assert_eq!(cold_build_job(&shared, JOB, &key, None), Ok(()));
    assert!(search_index_file_path(&database_path(&root)).is_file());
    assert_eq!(search_ids(&root, "a").map(|ids| ids.contains(&node_id(&root, "src/a.rs", "a"))), Some(true));
    assert!(recorded.logs.all().iter().all(|line| !line.contains("search sidecar")), "{:?}", recorded.logs.all());
}

#[test]
fn rit_a_sidecar_that_cannot_open_leaves_the_build_done_and_logs_the_warning() {
    let root = repo("cold-build-search-blocked-repo");
    let (shared, recorded) = idle_shared("cold-build-search-blocked");
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_index_file_path(&database_path(&root))).unwrap();
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(default_key(&key));
    assert_eq!(cold_build_job(&shared, JOB, &key, None), Ok(()));
    assert!(has_node(&root, "src/a.rs", "a"));
    let logs = recorded.logs.all();
    let warned = format!("{key}: search sidecar:");
    assert!(logs.iter().any(|line| line.starts_with(&warned)), "{logs:?}");
    assert!(shared.lock().failed_builds.is_empty());
}

#[test]
fn cold_builds_write_the_stores_bulk_bound_per_transaction() {
    assert_eq!(COLD_BUILD_FILES_PER_BATCH, 200);
}

#[test]
fn rit_scan_config_cold_build_skips_what_the_root_config_excludes() {
    let root = repo("cold-build-scan-config-repo");
    write(&root, "src/skip.rs", "pub fn skip() {}\n");
    write(&root, "ccting.json", r#"{"exclude":["src/skip.rs"]}"#);
    let (shared, _) = idle_shared("cold-build-scan-config");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(default_key(&key));
    assert_eq!(cold_build_job(&shared, JOB, &key, None), Ok(()));
    assert!(has_node(&root, "src/a.rs", "a"));
    assert!(!has_node(&root, "src/skip.rs", "skip"), "the root's exclude keeps the file out of the cold build");
}

#[test]
fn rit_a_cold_build_gives_the_shared_build_a_30_s_writer_timeout_not_the_short_sync_one() {
    let root = repo("cold-build-busy-timeout-repo");
    let (shared, _) = idle_shared_with("cold-build-busy-timeout", |options| {
        options.timing.store_busy_timeout = Duration::from_millis(250);
    });
    let key = root.to_string_lossy().into_owned();
    let mut seen: Option<(Duration, PathBuf, usize)> = None;
    let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, db_path, options, store_busy_timeout, _, _| {
        seen = Some((store_busy_timeout, db_path.to_path_buf(), options.files_per_batch));
        let mut result = new_index_result(0, 0.0);
        result.success = true;
        Ok(result)
    });
    assert_eq!(built, Ok(()));
    let (store_busy_timeout, db_path, files_per_batch) = seen.expect("the shared build ran");
    // A literal, not a constant: `Store::open_writer`'s writer policy, not the hold's configured 250 ms.
    assert_eq!(store_busy_timeout, Duration::from_secs(30));
    assert_eq!(db_path, database_path(&root));
    assert_eq!(files_per_batch, COLD_BUILD_FILES_PER_BATCH);
}

#[test]
fn rit_the_seam_leaves_rebuild_pid_released_and_classifies_a_failed_build() {
    let root = repo("cold-build-seam-failed-repo");
    let (shared, recorded) = idle_shared("cold-build-seam-failed");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(default_key(&key));
    let mut held_during = false;
    let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
        held_during = read_writer_lock(&root, REBUILD_LOCK_FILE).is_some();
        Err(ProjectIndexError { error: StoreError::ReadOnly, warnings: vec!["discard failed".into()] }.into())
    });
    assert!(matches!(built, Err(WatchSyncError::Failed(_))), "{built:?}");
    assert!(held_during, "the shared build runs with rebuild.pid taken");
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    assert!(matches!(
        try_acquire_writer_lock(&root, "cold-build", REBUILD_LOCK_FILE),
        Ok(WriterAcquire::Acquired { .. })
    ));
    release_writer_lock(&root, REBUILD_LOCK_FILE);
    let warned = format!("{}: discard failed", root.display());
    assert!(recorded.logs.all().contains(&warned), "{:?}", recorded.logs.all());
    let state = shared.lock();
    assert!(!state.building.contains(&default_key(&key)));
    assert!(state.failed_builds.contains(&default_key(&key)));
}

#[test]
fn rit_a_build_that_panics_frees_rebuild_pid_and_is_a_failed_build() {
    let root = repo("cold-build-panic-repo");
    let (shared, _) = idle_shared("cold-build-panic");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(default_key(&key));
    let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| panic!("the store vanished"));
    let failed = format!("the cold build of {key} panicked: the store vanished");
    assert_eq!(built, Err(WatchSyncError::Failed(failed)));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    let state = shared.lock();
    assert!(!state.building.contains(&default_key(&key)));
    assert!(state.failed_builds.contains(&default_key(&key)));
}

// Fork cold-build.ts:107-117 (4fdda779): the delay comes after `rebuild.pid` is taken and before the database is created.
#[test]
fn rit_the_delay_waits_after_rebuild_pid_is_taken_and_before_the_database_is_built() {
    let root = repo("cold-build-delay-order-repo");
    let (shared, _) = idle_shared("cold-build-delay-order");
    let key = root.to_string_lossy().into_owned();
    let composed = Cell::new(false);
    let waits = Cell::new(0);
    let seen_delay = Cell::new(None);
    let seen_in_wait: Cell<Option<(bool, bool, bool)>> = Cell::new(None);
    let built = job_with(
        &shared,
        JOB,
        &key,
        |name| (name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string()),
        |delay| {
            waits.set(waits.get() + 1);
            seen_delay.set(Some(delay));
            seen_in_wait.set(Some((
                read_writer_lock(&root, REBUILD_LOCK_FILE).is_some(),
                composed.get(),
                database_path(&root).exists(),
            )));
        },
        |_, _, _, _, _, _| {
            composed.set(true);
            let mut result = new_index_result(0, 0.0);
            result.success = true;
            Ok(result)
        },
    );
    assert_eq!(built, Ok(()));
    assert_eq!(waits.get(), 1, "the wait runs once");
    assert_eq!(seen_delay.get(), Some(Duration::from_millis(25)));
    assert!(composed.get(), "the build runs after waiting");
    assert_eq!(seen_in_wait.get(), Some((true, false, false)), "rebuild.pid held, nothing built yet");
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None, "rebuild.pid released after");
}

#[test]
fn rit_an_unset_knob_never_sleeps_and_the_build_still_runs() {
    let root = repo("cold-build-delay-unset-repo");
    let (shared, _) = idle_shared("cold-build-delay-unset");
    let key = root.to_string_lossy().into_owned();
    let slept = Cell::new(false);
    let composed = Cell::new(false);
    let built = job_with(&shared, JOB, &key, |_| None, |_| slept.set(true), |_, _, _, _, _, _| {
        composed.set(true);
        let mut result = new_index_result(0, 0.0);
        result.success = true;
        Ok(result)
    });
    assert_eq!(built, Ok(()));
    assert!(!slept.get());
    assert!(composed.get());
}

#[test]
fn an_explicit_build_pushes_its_kept_reports_to_its_request_in_order_and_another_build_pushes_none() {
    // Each report is kept whatever the time (`ProgressThinning::keep`): the first scanning count, phase changes,
    // whole-percent changes, the last item and the first pulse. The drops are progress_thinning_keep_tests' rows.
    let script = [
        (IndexPhase::Scanning, 1, 0, Some("src/a.rs")),
        (IndexPhase::Parsing, 0, 4, None),
        (IndexPhase::Parsing, 1, 4, Some("src/a.rs")),
        (IndexPhase::Parsing, 4, 4, Some("src/b.rs")),
        (IndexPhase::Parsing, 0, 0, None),
        (IndexPhase::Storing, 2, 4, None),
    ];
    let pushed = |phase, current, total, file: Option<&str>| {
        BuilderToServer::Push(BuilderPush::Progress {
            request: 7,
            progress: BuildProgress { phase, current, total, current_file: file.map(str::to_string) },
        })
    };
    let kept = vec![
        pushed(IndexPhase::Scanning, 1, 0, Some("src/a.rs")),
        pushed(IndexPhase::Parsing, 0, 4, None),
        pushed(IndexPhase::Parsing, 1, 4, Some("src/a.rs")),
        pushed(IndexPhase::Parsing, 4, 4, Some("src/b.rs")),
        pushed(IndexPhase::Parsing, 0, 0, None),
        pushed(IndexPhase::Storing, 2, 4, None),
    ];
    // (row, whether the job was queued as an explicit build, what it sends); request 7 is attached to the job either way.
    let rows = [("explicit", true, kept), ("ensure", false, vec![])];
    for (row, explicit, sent) in rows {
        let root = repo(&format!("cold-build-progress-{row}-repo"));
        let (shared, recorded) = idle_shared(&format!("cold-build-progress-{row}"));
        let key = root.to_string_lossy().into_owned();
        {
            let mut state = shared.lock();
            state.building.insert(default_key(&key));
            if explicit {
                state.explicit_builds.insert(default_key(&key));
            }
            state.progress_requests = HashMap::from([(JOB.to_string(), vec![7])]);
        }
        let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, report, _| {
            for (phase, current, total, file) in script {
                report(&IndexProgress { phase, current, total, current_file: file.map(str::to_string) });
            }
            let mut result = new_index_result(0, 0.0);
            result.success = true;
            Ok(result)
        });
        assert_eq!(built, Ok(()), "{row}");
        assert_eq!(recorded.sent.all(), sent, "{row}");
    }
}

mod integration {
    use super::*;

    #[test]
    fn a_stop_stamped_during_the_build_is_void_once_the_build_commits_and_stands_when_it_does_not() {
        let stop = "cold-build job stopped at its deadline of 50 ms (CCTING_COLD_BUILD_DEADLINE_MS); the next sync finishes its work";
        for (case, success, kept) in [("built", true, None), ("not built", false, Some(stop))] {
            let root = repo(&format!("cold-build-stamp-{case}-repo"));
            let (shared, _) = idle_shared_with(&format!("cold-build-stamp-{case}"), |options| {
                options.timing.cold_build_deadline = Duration::from_millis(50);
            });
            let key = root.to_string_lossy().into_owned();
            {
                let mut state = shared.lock();
                state.building.insert(default_key(&key));
                state.cancellations.insert(JOB.into(), Arc::new(AtomicBool::new(false)));
                state.job_clocks.insert(JOB.into(), JobClock {
                    kind: JobKind::ColdBuild,
                    root: key.clone(),
                    started_ms: 0,
                    deadline: job_deadline(JobKind::ColdBuild, &shared.options.timing),
                    ended: false,
                    stopped_ms: None,
                    stop: None,
                });
            }
            let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
                poll_deadlines(&shared);
                let mut result = new_index_result(0, 0.0);
                result.success = success;
                Ok(result)
            });
            assert_eq!(built, Ok(()), "{case}");
            let state = shared.lock();
            assert!(state.cancelled(JOB), "{case}");
            assert!(state.job_clocks[JOB].ended, "{case}");
            assert_eq!(state.job_clocks[JOB].stop.as_deref(), kept, "{case}");
            assert_eq!(state.building.contains(&default_key(&key)), !success, "{case}");
            assert!(state.failed_builds.is_empty(), "{case}");
        }
    }

    #[test]
    fn rit_a_build_another_process_is_running_is_contention_not_a_failed_build() {
        let root = repo("cold-build-busy-repo");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared("cold-build-busy");
        other.holds(&root, REBUILD_LOCK_FILE);
        let key = root.to_string_lossy().into_owned();
        shared.lock().building.insert(default_key(&key));
        let looked_up = Cell::new(false);
        let waited = Cell::new(false);
        let composed = Cell::new(false);
        let built = job_with(
            &shared,
            JOB,
            &key,
            |name| {
                looked_up.set(true);
                (name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string())
            },
            |_| waited.set(true),
            |_, _, _, _, _, _| {
                composed.set(true);
                Ok(new_index_result(0, 0.0))
            },
        );
        assert_eq!(built, Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into())));
        assert!(!looked_up.get(), "a rebuild.pid not taken never reads the knob");
        assert!(!waited.get(), "nor waits");
        assert!(!composed.get(), "nor builds");
        let state = shared.lock();
        assert!(state.building.is_empty() && state.failed_builds.is_empty(), "a later ensure asks again");
    }

    // Fork seed-host.ts:75-80: the job runs the admission again when it starts; a refusal is not a failed build.
    #[test]
    fn a_cold_build_of_the_home_directory_is_refused_before_anything_is_written_and_not_marked_failed() {
        let root = repo("cold-build-home-repo");
        let (shared, _) = idle_shared_with("cold-build-home", |options| {
            options.home = Some(root.to_path_buf());
            options.env = Arc::new(|_: &str| None);
        });
        let key = root.to_string_lossy().into_owned();
        shared.lock().building.insert(default_key(&key));
        let composed = Cell::new(false);
        let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        assert_eq!(built, Err(WatchSyncError::Failed("the cold build was not started: your home directory".into())));
        assert!(!composed.get(), "nothing was built");
        let entries: Vec<_> = std::fs::read_dir(&*root).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, ["src"], "nothing was written into the root, no index folder nor rebuild.pid");
        let state = shared.lock();
        assert!(state.building.is_empty(), "the root stops counting as building");
        assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
    }

    // A refused build releases the rebuild.pid handed over by its caller.
    #[test]
    fn zit_a_refused_cold_build_lets_go_of_the_rebuild_pid_handed_over_to_it() {
        let root = repo("cold-build-refused-held-repo");
        let (shared, _) = idle_shared_with("cold-build-refused-held", |options| {
            options.home = Some(root.to_path_buf());
            options.env = Arc::new(|_: &str| None);
        });
        assert!(matches!(try_acquire_writer_lock(&root, "register", REBUILD_LOCK_FILE), Ok(WriterAcquire::Acquired { .. })));
        let key = root.to_string_lossy().into_owned();
        shared.lock().building.insert(default_key(&key));
        let composed = Cell::new(false);
        let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        assert_eq!(built, Err(WatchSyncError::Failed("the cold build was not started: your home directory".into())));
        assert!(!composed.get());
        let state = shared.lock();
        assert!(state.building.is_empty() && state.failed_builds.is_empty());
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    }

    // Fork seed-host.ts:79 and seed.ts:801-803 (4fdda779): a root queued as a plain directory is refused when it is
    // inside git by the time its job starts; a refusal is not a failed build.
    #[test]
    fn a_plain_root_that_gained_git_before_its_job_starts_is_refused_before_anything_is_written_and_not_marked_failed() {
        let root = repo("cold-build-gained-git-repo");
        let (shared, _) = idle_shared("cold-build-gained-git");
        let key = root.to_string_lossy().into_owned();
        {
            let mut state = shared.lock();
            state.building.insert(default_key(&key));
            state.plain_cold_builds.insert(default_key(&key));
        }
        std::fs::create_dir(root.join(".git")).unwrap();
        let composed = Cell::new(false);
        let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        let refused = format!("the cold build was not started: {key} is now inside a git repository");
        assert_eq!(built, Err(WatchSyncError::Failed(refused)));
        assert!(!composed.get(), "nothing was built");
        let mut entries: Vec<_> = std::fs::read_dir(&*root).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        entries.sort();
        assert_eq!(entries, [".git", "src"], "nothing was written into the root, no index folder nor rebuild.pid");
        let state = shared.lock();
        assert!(state.building.is_empty(), "the root stops counting as building");
        assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
        assert!(state.plain_cold_builds.is_empty(), "the job took its plain mark");
    }

    // Fork seed-host.ts:75-80: a root swapped for a link since it was queued is refused, and its queued key, not the
    // link's target, stops counting as building.
    #[cfg(unix)]
    #[test]
    fn a_root_swapped_for_a_link_before_its_job_starts_is_refused_and_its_queued_key_stops_building() {
        let queued = temp_dir("cold-build-moved-queued");
        let target = repo("cold-build-moved-target");
        let key = queued.to_string_lossy().into_owned();
        let (shared, _) = idle_shared("cold-build-moved");
        shared.lock().building.insert(default_key(&key));
        std::fs::remove_dir(&*queued).unwrap();
        std::os::unix::fs::symlink(&*target, &*queued).unwrap();
        let composed = Cell::new(false);
        let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        let target_path = target.to_string_lossy().into_owned();
        let refused = format!(
            "the cold build was not started: {key} now resolves to {target_path}, not {key} as when the build was approved"
        );
        assert_eq!(built, Err(WatchSyncError::Failed(refused)));
        assert!(!composed.get(), "nothing was built");
        let entries: Vec<_> = std::fs::read_dir(&*target).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, ["src"], "nothing was written into the target, no index folder nor rebuild.pid");
        let state = shared.lock();
        assert!(state.building.is_empty(), "the queued key stops counting as building");
        assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
    }

    #[test]
    fn a_cold_build_clears_the_recorded_layer_failure_only_when_it_takes_rebuild_pid() {
        for (case, refused, held_elsewhere, kept) in [
            ("refused", true, false, true),
            ("rebuild-pid-held", false, true, true),
            ("built", false, false, false),
        ] {
            let root = repo(&format!("cold-build-failure-{case}-repo"));
            let name = format!("cold-build-failure-{case}");
            let (shared, _) = if refused {
                idle_shared_with(&name, |options| {
                    options.home = Some(root.to_path_buf());
                    options.env = Arc::new(|_: &str| None);
                })
            } else {
                idle_shared(&name)
            };
            let other = held_elsewhere.then(OtherProcess::start);
            if let Some(other) = &other {
                other.holds(&root, REBUILD_LOCK_FILE);
            }
            let key = root.to_string_lossy().into_owned();
            shared.lock().layer_failures.insert(default_key(&key), "stopped".into());
            let built = job_with(&shared, JOB, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
                let mut result = new_index_result(0, 0.0);
                result.success = true;
                Ok(result)
            });
            assert_eq!(built.is_ok(), !kept, "{case}");
            let failure = shared.lock().layer_failures.get(&default_key(&key)).cloned();
            assert_eq!(failure.as_deref(), kept.then_some("stopped"), "{case}");
        }
    }
}
