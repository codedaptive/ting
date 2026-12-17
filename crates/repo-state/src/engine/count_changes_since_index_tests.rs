// codechi:test rit
//! `count_changes_since_index`: the status count run inline on the caller's thread and reader. It takes no slot,
//! deadline or worker, and counts through the same core as the bounded measurement.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

use super::changes_since_index::{
    changes_since_index, changes_since_index_with_phases, ACTIVE_MEASUREMENTS,
};
use super::changes_since_index_options::ChangesSinceIndexOptions;
use super::count_changes_since_index::count_changes_since_index_with_phases;
use ::index::engine::engine_test_support::built;
use ::index::engine::engine_test_support::put;
use ::index::engine::engine_test_support::snapshot;
use super::measurement_phase::MeasurementPhase;
use super::measurement_stop::MeasurementStop;
use super::measurement_test_lock::probe;
use super::measurement_test_support::{
    database_of, database_reader, HeldCaller, PhaseHook, LIMIT, LONG,
};
use super::pending_change_counts::PendingChangeCounts;
use ::source_files::ScanConfig;
use ::store::StoreError;
use crate::count_changes_since_index;

const FILES: [(&str, &str); 4] = [
    ("a.rs", "pub fn a() {}\n"),
    ("b.rs", "pub fn b() {}\n"),
    ("c.rs", "pub fn c() {}\n"),
    ("keep/d.rs", "pub fn d() {}\n"),
];

type Answer = Result<Option<PendingChangeCounts>, StoreError>;

fn counts(added: usize, modified: usize, removed: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        modified,
        removed,
    }
}

fn candidate(path: &str) -> MeasurementPhase {
    MeasurementPhase::Candidate(path.into())
}

fn count_now(root: &Path, database: &Path) -> Result<PendingChangeCounts, StoreError> {
    count_changes_since_index(root, &database_reader(database), &ScanConfig::default())
}

/// A measurement of `root` with budget `LONG`, whose worker is held at `hold` until released.
fn held_bounded(root: PathBuf, hold: MeasurementPhase) -> HeldCaller<Answer> {
    let database = database_of(&root);
    HeldCaller::start(hold, move |hook| {
        let options = ChangesSinceIndexOptions {
            timeout: LONG,
            ..Default::default()
        };
        changes_since_index_with_phases(&root, &database_reader(&database), &options, hook)
    })
}

#[test]
fn rit_zero_when_the_index_matches_the_disk() {
    let _probe = probe();
    let (project, _writer) = built("count-zero", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    assert_eq!(
        count_now(&root, &database_of(&root)).unwrap(),
        counts(0, 0, 0)
    );
}

#[test]
fn rit_an_added_file_is_counted_as_added() {
    let _probe = probe();
    let (project, _writer) = built("count-added", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    assert_eq!(
        count_now(&root, &database_of(&root)).unwrap(),
        counts(1, 0, 0)
    );
}

#[test]
fn rit_a_changed_file_is_counted_as_modified() {
    let _probe = probe();
    let (project, _writer) = built("count-modified", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "a.rs", "pub fn a() { 1 }\n");
    let root = project.to_path_buf();
    assert_eq!(
        count_now(&root, &database_of(&root)).unwrap(),
        counts(0, 1, 0)
    );
}

#[test]
fn rit_a_removed_file_is_counted_as_removed() {
    let _probe = probe();
    let (project, _writer) = built("count-removed", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "c.rs", "");
    let root = project.to_path_buf();
    assert_eq!(
        count_now(&root, &database_of(&root)).unwrap(),
        counts(0, 0, 1)
    );
}

#[test]
fn rit_a_same_size_edit_with_its_old_modification_time_is_still_modified() {
    let _probe = probe();
    let (project, _writer) = built("count-same-size", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let path = root.join("a.rs");
    let old = std::fs::metadata(&path).unwrap().modified().unwrap();
    put(&root, "a.rs", "pub fn z() {}\n");
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(old)
        .unwrap();
    assert_eq!(
        count_now(&root, &database_of(&root)).unwrap(),
        counts(0, 1, 0),
        "content is compared"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_inline_count_matches_the_bounded_count_on_the_same_tree() {
    let _probe = probe();
    let (project, _writer) = built("count-matches-bounded", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "a.rs", "pub fn a() { 1 }\n");
    put(&project, "e.rs", "pub fn e() {}\n");
    put(&project, "c.rs", "");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let bounded = changes_since_index(
        &root,
        &database_reader(&database),
        &ChangesSinceIndexOptions {
            timeout: LONG,
            ..ChangesSinceIndexOptions::default()
        },
    );
    assert_eq!(count_now(&root, &database).unwrap(), counts(1, 1, 1));
    assert_eq!(
        bounded.unwrap(),
        Some(counts(1, 1, 1)),
        "the bounded count agrees with the inline count"
    );
}

#[test]
fn rit_a_store_error_comes_back_as_the_callers_own_error() {
    let _probe = probe();
    let (project, _writer) = built("count-store-error", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    let reader = database_reader(&database);
    // The reader's WAL can still serve pages after the main file is truncated: damage both backing files.
    // This forces a real read error without SQL or access to the store's private connection.
    drop(_writer);
    for path in [&database, &database.with_extension("db-wal")] {
        std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_len(0)
            .unwrap();
    }
    let original = reader.file_hashes().unwrap_err();
    let counted = count_changes_since_index(&root, &reader, &ScanConfig::default()).unwrap_err();
    assert_eq!(std::mem::discriminant(&counted), std::mem::discriminant(&original));
    assert_eq!(
        counted.to_string(),
        original.to_string(),
        "the caller gets the store's own error, not unknown"
    );
}

#[test]
fn rit_reads_through_the_callers_connection_after_the_database_path_is_removed() {
    let _probe = probe();
    let (project, _writer) = built("count-removed-database", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let reader = database_reader(&database);
    std::fs::remove_file(&database).unwrap();
    let counted = count_changes_since_index(&root, &reader, &ScanConfig::default());
    assert_eq!(
        counted.unwrap(),
        counts(1, 0, 0),
        "the open reader answers; the path is not reopened"
    );
}

#[test]
fn rit_every_phase_runs_on_the_callers_thread() {
    let _probe = probe();
    let (project, _writer) = built("count-caller-thread", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let reader = database_reader(&database_of(&root));
    let seen: Arc<Mutex<Vec<ThreadId>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = seen.clone();
    let hook: PhaseHook = Arc::new(move |_: MeasurementPhase, _: &MeasurementStop| {
        recorded.lock().unwrap().push(std::thread::current().id());
    });
    let counted =
        count_changes_since_index_with_phases(&root, &reader, &ScanConfig::default(), hook);
    assert_eq!(counted.unwrap(), counts(1, 0, 0));
    let seen = seen.lock().unwrap();
    assert!(
        !seen.is_empty(),
        "the count reports its phases through the hook"
    );
    assert!(
        seen.iter().all(|id| *id == std::thread::current().id()),
        "no phase runs on another thread"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_answers_while_both_measurement_slots_are_held() {
    let _probe = probe();
    let (first, _first_writer) = built("count-slots-first", &FILES);
    let (second, _second_writer) = built("count-slots-second", &FILES);
    let (third, _third_writer) = built("count-slots-third", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&third, "e.rs", "pub fn e() {}\n");
    let mut first_held = held_bounded(first.to_path_buf(), candidate("a.rs"));
    first_held.wait_reached();
    assert_eq!(ACTIVE_MEASUREMENTS.unfinished(), 1, "the first measurement holds one slot");
    // Admission takes the registry lock and waits if it is held. Reaching the candidate hook confirms that
    // the first worker is admitted and holds its slot before the second caller starts.
    let mut second_held = held_bounded(second.to_path_buf(), candidate("a.rs"));
    second_held.wait_reached();
    assert_eq!(
        ACTIVE_MEASUREMENTS.unfinished(),
        2,
        "both measurements hold a slot before the inline count"
    );
    let third_root = third.to_path_buf();
    let inline = count_now(&third_root, &database_of(&third_root));
    assert_eq!(
        ACTIVE_MEASUREMENTS.unfinished(),
        2,
        "both slots are still held after the inline count"
    );
    assert_eq!(
        inline.unwrap(),
        counts(1, 0, 0),
        "the inline count needs no slot"
    );
    assert_eq!(
        first_held.finish_within(LONG + LIMIT).unwrap(),
        Some(counts(0, 0, 0))
    );
    assert_eq!(
        second_held.finish_within(LONG + LIMIT).unwrap(),
        Some(counts(0, 0, 0))
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_a_held_inline_count_answers_exactly_once_released() {
    let _probe = probe();
    let (project, _writer) = built("count-held", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let mut held = HeldCaller::start(candidate("a.rs"), move |hook| {
        count_changes_since_index_with_phases(
            &root,
            &database_reader(&database),
            &ScanConfig::default(),
            hook,
        )
    });
    held.wait_reached();
    assert_eq!(
        held.finish_within(LONG + LIMIT).unwrap(),
        counts(1, 0, 0),
        "no bound ends the wait: the answer is the exact count"
    );
}

#[test]
fn rit_a_tracked_file_the_discovery_settings_exclude_is_counted_as_removed() {
    let _probe = probe();
    let (project, _writer) = built("count-excluded", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let scan = ScanConfig {
        exclude: vec!["keep/d.rs".into()],
        ..ScanConfig::default()
    };
    let counted = count_changes_since_index(&root, &database_reader(&database_of(&root)), &scan);
    assert_eq!(counted.unwrap(), counts(0, 0, 1));
}

#[test]
fn rit_file_lost_after_discovery_is_removed_on_the_first_count() {
    let _probe = probe();
    let (project, _writer) = built("count-disappear", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let reader = database_reader(&database_of(&root));
    let vanish = root.clone();
    let hook: PhaseHook = Arc::new(move |phase: MeasurementPhase, _: &MeasurementStop| {
        if phase == candidate("b.rs") {
            put(&vanish, "b.rs", "");
        }
    });
    let during =
        count_changes_since_index_with_phases(&root, &reader, &ScanConfig::default(), hook);
    assert_eq!(
        during.unwrap(),
        counts(0, 0, 1),
        "the discovered tracked file lost before its read is removed immediately"
    );
    let after = count_changes_since_index(&root, &reader, &ScanConfig::default());
    assert_eq!(
        after.unwrap(),
        counts(0, 0, 1),
        "discovery no longer lists it, so it is removed"
    );
}

#[test]
fn rit_counting_leaves_the_store_unchanged() {
    let _probe = probe();
    let (project, writer) = built("count-read-only", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    put(&project, "c.rs", "");
    let root = project.to_path_buf();
    let before = snapshot(&writer);
    let counted = count_now(&root, &database_of(&root));
    assert_eq!(counted.unwrap(), counts(1, 0, 1));
    assert_eq!(
        snapshot(&writer),
        before,
        "counting writes nothing to the index"
    );
}
