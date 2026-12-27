// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::changes_since_index_report::{changes_since_index_with_phases, ACTIVE_MEASUREMENTS};
use ::index::engine::engine_test_support::built;
use ::index::engine::engine_test_support::put;
use super::measurement_phase::{MeasurementPhase, PhaseHook};
use super::measurement_stop::MeasurementStop;
use super::measurement_test_lock::probe;
use super::measurement_test_support::{
    database_of, database_reader, wait_until, EndMeasurements, HeldCaller, LIMIT, LONG,
};
use super::measurement_worker::measurement_worker;
use super::{changes_since_index_report, ChangesSinceIndexOptions, PendingChangeCounts, PendingChangeReport};
use ::source_files::ScanConfig;

#[test]
fn a_stop_requested_before_work_opens_no_reader_and_emits_no_phase() {
    let stop = MeasurementStop::default();
    stop.request();
    let (progress, receive) = std::sync::mpsc::sync_channel(0);
    let hook: PhaseHook = Arc::new(|_, _| panic!("stopped work must not enter a native phase"));
    let answer = super::measurement_worker::measurement_worker(
        std::path::Path::new("unused-root"),
        std::path::Path::new("missing-index.db"),
        &ScanConfig::default(),
        &progress,
        &stop,
        Some(hook),
    );
    assert_eq!(answer.unwrap(), None, "the missing index is never opened");
    assert!(matches!(receive.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)));
}

#[test]
fn rit_a_completion_observation_adds_no_cancellation_or_progress_boundary() {
    let (root, _writer) = built("worker-completion-boundary", &[("a.rs", "pub fn a() {}\n")]);
    put(&root, "a.rs", "pub fn changed() {}\n");
    let stop = MeasurementStop::default();
    let hook: PhaseHook = Arc::new(|phase, stop| {
        if matches!(phase, MeasurementPhase::Classified(..)) {
            stop.request();
        }
    });
    let (answer, checkpoints) = std::thread::scope(|scope| {
        let (progress, receive) = std::sync::mpsc::sync_channel(0);
        let observed = scope.spawn(move || receive.into_iter().count());
        let answer = measurement_worker(
            &root,
            &database_of(&root),
            &ScanConfig::default(),
            &progress,
            &stop,
            Some(hook),
        );
        drop(progress);
        (answer, observed.join().unwrap())
    });
    assert!(stop.requested(), "the completed classification requested stop");
    assert_eq!(
        answer.unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts { modified: 1, ..Default::default() }, sparse_unread: false }),
        "the final classification can finish before the next real stop check"
    );
    assert_eq!(
        checkpoints, 5,
        "only before work, hashes, discovery, after discovery and before the candidate"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_real_shared_counts_use_one_worker_and_the_first_scan_and_index() {
    let _probe = probe();
    let (project, _writer) = built("shared-pinned", &[("a.rs", "pub fn a() {}\n")]);
    let (other, _other_writer) = built(
        "shared-wrong-index",
        &[("different.rs", "pub fn different() {}\n")],
    );
    let _end = EndMeasurements;
    put(&project, "a.rs", "pub fn a_changed() {}\n");
    put(&project, "b.rs", "pub fn b() {}\n");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let worker_root = root.clone();
    let runs = Arc::new(AtomicUsize::new(0));
    let invocations = runs.clone();
    let mut owner = HeldCaller::start(MeasurementPhase::Reader, move |hold| {
        let hook: PhaseHook = Arc::new(move |phase: MeasurementPhase, stop: &MeasurementStop| {
            if phase == MeasurementPhase::Reader {
                invocations.fetch_add(1, Ordering::SeqCst);
            }
            hold(phase, stop);
        });
        let options = ChangesSinceIndexOptions {
            timeout: LONG,
            ..Default::default()
        };
        changes_since_index_with_phases(&worker_root, &database_reader(&database), &options, hook)
    });
    owner.wait_reached();
    let spelled = root.join("nonexistent").join("..");
    let wrong = database_reader(&database_of(&other));
    let late_runs = Arc::new(AtomicUsize::new(0));
    let late_invocations = late_runs.clone();
    let (joined, slots, owner_answer, late_answer) = std::thread::scope(|scope| {
        let late = scope.spawn(|| {
            let options = ChangesSinceIndexOptions {
                timeout: LONG,
                scan: ScanConfig {
                    exclude: vec!["**".into()],
                    ..Default::default()
                },
                ..Default::default()
            };
            let hook: PhaseHook = Arc::new(move |_, _| {
                late_invocations.fetch_add(1, Ordering::SeqCst);
            });
            changes_since_index_with_phases(&spelled, &wrong, &options, hook)
        });
        let joined = wait_until(|| ACTIVE_MEASUREMENTS.waiters(&root) == 2);
        let slots = ACTIVE_MEASUREMENTS.unfinished();
        let first = owner.finish_within(LONG + LIMIT);
        (joined, slots, first, late.join().unwrap())
    });
    crate::end_freshness_measurements();
    assert!(joined, "the late caller actually joined before release");
    assert_eq!(slots, 1, "two real callers occupy exactly one slot");
    let expected = PendingChangeCounts {
        added: 1,
        modified: 1,
        removed: 0,
    };
    assert_eq!(owner_answer.unwrap(), Some(PendingChangeReport { counts: expected, sparse_unread: false }));
    assert_eq!(
        late_answer.unwrap(),
        Some(PendingChangeReport { counts: expected, sparse_unread: false }),
        "later scan and index do not override the first"
    );
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert_eq!(late_runs.load(Ordering::SeqCst), 0);
    put(&root, "c.rs", "pub fn c() {}\n");
    assert_eq!(
        changes_since_index_report(
            &root,
            &database_reader(&database_of(&root)),
            &ChangesSinceIndexOptions {
                timeout: LONG,
                ..ChangesSinceIndexOptions::default()
            }
        )
        .unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts { added: 2, ..expected }, sparse_unread: false }),
        "completed answers are not memoized"
    );
}
