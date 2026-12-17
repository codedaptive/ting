// codechi:test rit
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::changes_since_index::{
    changes_since_index, changes_since_index_with_phases, ACTIVE_MEASUREMENTS,
};
use super::changes_since_index_options::ChangesSinceIndexOptions;
use ::index::engine::engine_test_support::built;
use ::index::engine::engine_test_support::put;
use super::measurement_phase::MeasurementPhase;
use super::measurement_stop::MeasurementStop;
use super::measurement_test_lock::probe;
use super::measurement_test_support::{
    database_of, database_reader, wait_until, Hold, PhaseHook, LIMIT, LONG,
};
use super::pending_change_counts::PendingChangeCounts;
use ::source_files::ScanConfig;
use ::store::Store;
use ::store::StoreError;

const FILES: [(&str, &str); 4] = [
    ("a.rs", "pub fn a() {}\n"),
    ("b.rs", "pub fn b() {}\n"),
    ("c.rs", "pub fn c() {}\n"),
    ("keep/d.rs", "pub fn d() {}\n"),
];

// Five tracked files, so the candidates run a.rs first and z.rs last.
const RACE_FILES: [(&str, &str); 5] = [
    ("a.rs", "pub fn a() {}\n"),
    ("b.rs", "pub fn b() {}\n"),
    ("c.rs", "pub fn c() {}\n"),
    ("d.rs", "pub fn d() {}\n"),
    ("z.rs", "pub fn z() {}\n"),
];

fn reader(root: &Path) -> Store {
    Store::open_reader(&root.parent().unwrap().join("index.db")).unwrap()
}

fn counts(added: usize, modified: usize, removed: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        modified,
        removed,
    }
}

/// Accept the original NoIndex failure, or its shared Unreadable form with the pinned index path and original Display.
fn is_shared_failure(error: &StoreError, database: &Path, original: &str) -> bool {
    match error {
        StoreError::NoIndex { path } => path.as_path() == database,
        StoreError::Unreadable { path, reason } => {
            path.as_path() == database && reason.as_str() == original
        }
        _ => false,
    }
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_an_edit_an_add_and_a_delete_are_counted_against_the_index() {
    let _probe = probe();
    let (root, _writer) = built("changes-since-index", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    let options = ChangesSinceIndexOptions {
        timeout: LONG,
        ..ChangesSinceIndexOptions::default()
    };
    assert_eq!(
        changes_since_index(&root, &store, &options).unwrap(),
        Some(counts(0, 0, 0))
    );
    put(&root, "a.rs", "pub fn a() {}\npub fn a2() {}\n");
    put(&root, "c.rs", "");
    put(&root, "e.rs", "pub fn e() {}\n");
    put(&root, "f.rs", "pub fn f() {}\n");
    assert_eq!(
        changes_since_index(&root, &store, &options).unwrap(),
        Some(counts(2, 1, 1))
    );
}

#[cfg(unix)]
#[test]
fn rit_discovery_settings_decide_what_is_removed_and_an_unreadable_file_is_not_counted() {
    use std::os::unix::fs::PermissionsExt;

    struct RestoreRead(std::path::PathBuf, std::fs::Permissions);
    impl Drop for RestoreRead {
        fn drop(&mut self) {
            std::fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }

    let _probe = probe();
    let (root, _writer) = built("changes-since-index-scope", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    put(&root, "b.rs", "pub fn changed_b() {}\n");
    let path = root.join("b.rs");
    let _restore = RestoreRead(
        path.clone(),
        std::fs::metadata(&path).unwrap().permissions(),
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o0)).unwrap();
    let scan = ScanConfig {
        exclude: vec!["keep/".into()],
        ..ScanConfig::default()
    };
    assert!(::source_files::scan_directory(&root, &scan)
        .iter()
        .any(|p| p == "b.rs"));
    assert!(
        ::source_files::read_bounded_source(&path).is_err(),
        "fixture must really be unreadable"
    );
    let options = ChangesSinceIndexOptions {
        scan,
        ..ChangesSinceIndexOptions::default()
    };
    // Discovery keeps the regular unreadable file; only the excluded `keep/d.rs` is removed.
    assert_eq!(
        changes_since_index(&root, &store, &options).unwrap(),
        Some(counts(0, 0, 1))
    );
    assert_eq!(
        crate::count_changes_since_index(&root, &store, &options.scan).unwrap(),
        counts(0, 0, 1)
    );
    crate::end_freshness_measurements();
}

#[test]
fn rit_a_tracked_file_replaced_by_a_directory_is_removed_by_discovery() {
    let _probe = probe();
    let (root, _writer) = built("changes-since-index-directory", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    std::fs::remove_file(root.join("b.rs")).unwrap();
    std::fs::create_dir_all(root.join("b.rs")).unwrap();
    let scan = ScanConfig {
        exclude: vec!["keep/".into()],
        ..ScanConfig::default()
    };
    let options = ChangesSinceIndexOptions {
        scan,
        timeout: LONG,
        ..ChangesSinceIndexOptions::default()
    };
    assert_eq!(
        changes_since_index(&root, &store, &options).unwrap(),
        Some(counts(0, 0, 2))
    );
}

#[test]
fn a_zero_bound_answers_unknown() {
    let _probe = probe();
    let (root, _writer) = built("changes-since-index-zero", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    let start = Instant::now();
    let reads = AtomicU64::new(0);
    let clock = || {
        assert_eq!(
            reads.fetch_add(1, Ordering::SeqCst),
            0,
            "zero budget must stop at entry, not after discovery"
        );
        start
    };
    let options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &clock,
        ..Default::default()
    };
    assert_eq!(changes_since_index(&root, &store, &options).unwrap(), None);
    assert_eq!(reads.load(Ordering::SeqCst), 1);
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_a_bound_passed_mid_count_answers_unknown_and_one_not_reached_answers_the_counts() {
    let _probe = probe();
    let (root, _writer) = built("changes-since-index-clock", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    put(&root, "e.rs", "pub fn e() {}\n");
    let start = Instant::now();
    let reached = Arc::new(AtomicBool::new(false));
    let candidate_seen = reached.clone();
    let hook: PhaseHook = Arc::new(move |phase, _| {
        if matches!(phase, MeasurementPhase::Candidate(_)) {
            candidate_seen.store(true, Ordering::SeqCst);
        }
    });
    // Only an observed candidate advances the injected clock; polling cannot spend the measurement budget.
    let clock = || {
        if reached.load(Ordering::SeqCst) {
            start + LONG * 2
        } else {
            start
        }
    };
    let short = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &clock,
        ..Default::default()
    };
    assert_eq!(
        changes_since_index_with_phases(&root, &store, &short, hook).unwrap(),
        None
    );
    assert!(reached.load(Ordering::SeqCst), "the bound passes mid-count");
    // The injected clock stands still; only the real elapsed-time bound guards against a hang.
    let long = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &|| start,
        ..Default::default()
    };
    assert_eq!(
        changes_since_index(&root, &store, &long).unwrap(),
        Some(counts(1, 0, 0))
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_discovered_file_gone_before_read_is_removed_on_the_first_count() {
    let _probe = probe();
    let (root, _writer) = built("changes-since-index-race", &RACE_FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    let removed = Arc::new(AtomicBool::new(false));
    let flag = removed.clone();
    let path = root.to_path_buf();
    // The worker reaches the candidate z.rs only after discovery listed it, and before it reads it: deleting it there
    // is the race, decided by the phase the worker reports, not by a count of clock samples.
    let delete_before_read = Arc::new(move |phase: MeasurementPhase, _: &MeasurementStop| {
        if phase == MeasurementPhase::Candidate("z.rs".into()) {
            std::fs::remove_file(path.join("z.rs")).unwrap();
            flag.store(true, Ordering::SeqCst);
        }
    });
    let options = ChangesSinceIndexOptions {
        timeout: LONG,
        ..ChangesSinceIndexOptions::default()
    };
    let first =
        changes_since_index_with_phases(&root, &store, &options, delete_before_read).unwrap();
    assert!(
        removed.load(Ordering::SeqCst),
        "z.rs was listed by discovery and then deleted before its read"
    );
    assert_eq!(
        first,
        Some(counts(0, 0, 1)),
        "a discovered tracked file lost before its read is removed immediately"
    );
    let next = changes_since_index(
        &root,
        &store,
        &ChangesSinceIndexOptions {
            timeout: LONG,
            ..ChangesSinceIndexOptions::default()
        },
    )
    .unwrap();
    assert_eq!(
        next,
        Some(counts(0, 0, 1)),
        "discovery no longer lists z.rs, so the next count removes it"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_counting_leaves_the_store_untouched() {
    let _probe = probe();
    let (root, writer) = built("changes-since-index-read-only", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let store = reader(&root);
    put(&root, "a.rs", "pub fn a() {}\npub fn a2() {}\n");
    put(&root, "e.rs", "pub fn e() {}\n");
    let before = (
        writer.revision().unwrap(),
        writer.file_hashes().unwrap(),
        writer.counts().unwrap(),
    );
    changes_since_index(
        &root,
        &store,
        &ChangesSinceIndexOptions {
            timeout: LONG,
            ..ChangesSinceIndexOptions::default()
        },
    )
    .unwrap();
    assert_eq!(
        (
            writer.revision().unwrap(),
            writer.file_hashes().unwrap(),
            writer.counts().unwrap()
        ),
        before
    );
}

// Shared-measurement tests: the owner's clock parks before its first receive, keeping the worker's initial progress
// send blocked. Dropping the release sender unblocks the clock even on assertion failure. Coordination uses `LIMIT`;
// the measurement uses the owner's budget, and thread joins wait for exit.

#[test]
fn rit_shared_measurement_zero_bound_joins_root_in_flight() {
    let _probe = probe();
    let (project, _writer) = built("shared-measurement-join", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let start = Instant::now();
    let (held, parked, release) = Hold::new(start, start);
    let owner_clock = || held.clock();
    let owner_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &owner_clock,
        ..Default::default()
    };
    let joiner_options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &Instant::now,
        ..Default::default()
    };
    let (owner, joiner) = std::thread::scope(|scope| {
        let release = release;
        let owner =
            scope.spawn(|| changes_since_index(&root, &database_reader(&database), &owner_options));
        parked
            .recv_timeout(LIMIT)
            .expect("the owner parks at its first checkpoint");
        let joiner = scope
            .spawn(|| changes_since_index(&root, &database_reader(&database), &joiner_options));
        assert!(
            wait_until(|| ACTIVE_MEASUREMENTS.waiters(&root) == 2),
            "the joiner is registered"
        );
        drop(release);
        (owner.join().unwrap(), joiner.join().unwrap())
    });
    assert_eq!(owner.unwrap(), Some(counts(1, 0, 0)));
    assert_eq!(
        joiner.unwrap(),
        Some(counts(1, 0, 0)),
        "a zero bound joins the measurement in flight, not unknown"
    );
}

#[test]
fn rit_shared_measurement_spelling_joins_root_in_flight() {
    let _probe = probe();
    let (project, _writer) = built("shared-measurement-spelling", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let spelled = root.join("keep").join("..");
    let database = database_of(&root);
    let start = Instant::now();
    let (held, parked, release) = Hold::new(start, start);
    let owner_clock = || held.clock();
    let owner_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &owner_clock,
        ..Default::default()
    };
    let joiner_options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &Instant::now,
        ..Default::default()
    };
    let (owner, joiner) = std::thread::scope(|scope| {
        let release = release;
        let owner =
            scope.spawn(|| changes_since_index(&root, &database_reader(&database), &owner_options));
        parked
            .recv_timeout(LIMIT)
            .expect("the owner parks at its first checkpoint");
        let joiner = scope
            .spawn(|| changes_since_index(&spelled, &database_reader(&database), &joiner_options));
        assert!(
            wait_until(|| ACTIVE_MEASUREMENTS.waiters(&root) == 2),
            "the spelling joins the registered owner"
        );
        drop(release);
        (owner.join().unwrap(), joiner.join().unwrap())
    });
    assert_eq!(owner.unwrap(), Some(counts(1, 0, 0)));
    assert_eq!(
        joiner.unwrap(),
        Some(counts(1, 0, 0)),
        "the same root under another spelling joins the measurement"
    );
}

#[test]
fn rit_shared_measurement_joins_root_in_flight_with_both_slots_held() {
    let _probe = probe();
    let (project, _writer) = built("shared-measurement-slots", &FILES);
    put(&project, "e.rs", "pub fn e() {}\n");
    let (other, _other_writer) = built("shared-measurement-slots-other", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&other, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let other_root = other.to_path_buf();
    let database = database_of(&root);
    let other_database = database_of(&other_root);
    let start = Instant::now();
    let (held, parked, release) = Hold::new(start, start);
    let (other_held, other_parked, other_release) = Hold::new(start, start);
    let owner_clock = || held.clock();
    let other_clock = || other_held.clock();
    let owner_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &owner_clock,
        ..Default::default()
    };
    let other_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &other_clock,
        ..Default::default()
    };
    let joiner_options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &Instant::now,
        ..Default::default()
    };
    let (owner, other_answer, joiner) = std::thread::scope(|scope| {
        let release = release;
        let other_release = other_release;
        let owner =
            scope.spawn(|| changes_since_index(&root, &database_reader(&database), &owner_options));
        parked
            .recv_timeout(LIMIT)
            .expect("the owner parks at its first checkpoint");
        let other_call = scope.spawn(|| {
            changes_since_index(
                &other_root,
                &database_reader(&other_database),
                &other_options,
            )
        });
        other_parked
            .recv_timeout(LIMIT)
            .expect("the other root takes the spare slot and parks");
        let joiner = scope
            .spawn(|| changes_since_index(&root, &database_reader(&database), &joiner_options));
        assert!(
            wait_until(|| ACTIVE_MEASUREMENTS.waiters(&root) == 2),
            "the joiner is registered with both slots held"
        );
        drop(release);
        drop(other_release);
        (
            owner.join().unwrap(),
            other_call.join().unwrap(),
            joiner.join().unwrap(),
        )
    });
    assert_eq!(owner.unwrap(), Some(counts(1, 0, 0)));
    assert_eq!(other_answer.unwrap(), Some(counts(1, 0, 0)));
    assert_eq!(
        joiner.unwrap(),
        Some(counts(1, 0, 0)),
        "the lookup by root precedes the cap: a join is not refused"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_shared_measurement_other_root_uses_the_spare_slot() {
    let _probe = probe();
    let (project, _writer) = built("shared-measurement-spare", &FILES);
    put(&project, "e.rs", "pub fn e() {}\n");
    let (other, _other_writer) = built("shared-measurement-spare-other", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&other, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let other_root = other.to_path_buf();
    let database = database_of(&root);
    let other_database = database_of(&other_root);
    let start = Instant::now();
    let (held, parked, release) = Hold::new(start, start);
    let owner_clock = || held.clock();
    let owner_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &owner_clock,
        ..Default::default()
    };
    let default = ChangesSinceIndexOptions {
        timeout: LONG,
        ..ChangesSinceIndexOptions::default()
    };
    let (owner, other_answer) = std::thread::scope(|scope| {
        let release = release;
        let owner =
            scope.spawn(|| changes_since_index(&root, &database_reader(&database), &owner_options));
        parked
            .recv_timeout(LIMIT)
            .expect("the owner parks at its first checkpoint");
        let other_answer =
            changes_since_index(&other_root, &database_reader(&other_database), &default);
        drop(release);
        (owner.join().unwrap(), other_answer)
    });
    assert_eq!(
        other_answer.unwrap(),
        Some(counts(1, 0, 0)),
        "another root is measured in the spare slot"
    );
    assert_eq!(owner.unwrap(), Some(counts(1, 0, 0)));
}

#[test]
fn rit_shared_measurement_store_error_reaches_every_caller() {
    let _probe = probe();
    let (project, _writer) = built("shared-measurement-error", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    let start = Instant::now();
    let (held, parked, release) = Hold::new(start, start);
    let owner_clock = || held.clock();
    let owner_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &owner_clock,
        ..Default::default()
    };
    let joiner_options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &Instant::now,
        ..Default::default()
    };
    let (owner, joiner) = std::thread::scope(|scope| {
        let release = release;
        let owner =
            scope.spawn(|| changes_since_index(&root, &database_reader(&database), &owner_options));
        parked
            .recv_timeout(LIMIT)
            .expect("the owner parks at its first checkpoint");
        let joiner = scope
            .spawn(|| changes_since_index(&root, &database_reader(&database), &joiner_options));
        assert!(
            wait_until(|| ACTIVE_MEASUREMENTS.waiters(&root) == 2),
            "the joiner is registered"
        );
        // Both readers are open already, so only the worker's own reader, opened after release, sees the index gone.
        std::fs::remove_file(&database).unwrap();
        drop(release);
        (owner.join().unwrap(), joiner.join().unwrap())
    });
    let original = match Store::open_reader(&database) {
        Err(err) => err.to_string(),
        Ok(_) => panic!("the removed index must not open"),
    };
    let owner = owner.expect_err("the owner's measurement fails with the store error");
    let joiner = joiner.expect_err("a joined caller gets the shared store error, not unknown");
    assert!(is_shared_failure(&owner, &database, &original), "{owner:?}");
    assert!(
        is_shared_failure(&joiner, &database, &original),
        "{joiner:?}"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_shared_measurement_unknown_settles_every_caller() {
    let _probe = probe();
    let (project, _writer) = built("shared-measurement-unknown", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let start = Instant::now();
    // After release the owner's clock is past its 60 second bound, so the shared measurement is unknown.
    let (held, parked, release) = Hold::new(start, start + Duration::from_secs(120));
    let owner_clock = || held.clock();
    let owner_options = ChangesSinceIndexOptions {
        timeout: LONG,
        clock: &owner_clock,
        ..Default::default()
    };
    let joiner_options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &Instant::now,
        ..Default::default()
    };
    let (owner, joiner) = std::thread::scope(|scope| {
        let release = release;
        let owner =
            scope.spawn(|| changes_since_index(&root, &database_reader(&database), &owner_options));
        parked
            .recv_timeout(LIMIT)
            .expect("the owner parks at its first checkpoint");
        let joiner = scope
            .spawn(|| changes_since_index(&root, &database_reader(&database), &joiner_options));
        assert!(
            wait_until(|| ACTIVE_MEASUREMENTS.waiters(&root) == 2),
            "the joiner is registered"
        );
        drop(release);
        (owner.join().unwrap(), joiner.join().unwrap())
    });
    assert_eq!(
        owner.unwrap(),
        None,
        "the owner's bound passed while its worker was held"
    );
    assert_eq!(
        joiner.unwrap(),
        None,
        "a joined caller shares the unknown answer"
    );
    let default = ChangesSinceIndexOptions {
        timeout: LONG,
        ..ChangesSinceIndexOptions::default()
    };
    assert_eq!(
        changes_since_index(&root, &database_reader(&database), &default).unwrap(),
        Some(counts(1, 0, 0)),
        "a settled unknown leaves no pending measurement, so a later call measures afresh"
    );
}
