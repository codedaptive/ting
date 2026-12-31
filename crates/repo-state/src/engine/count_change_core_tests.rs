// codechi:test rit
use std::sync::{Arc, Mutex};

use super::changes_since_index_report::changes_since_index_with_phases;
use super::count_change_core::{count_change_core, CountPhase};
use super::count_changes_since_index::count_changes_since_index_with_phases;
use ::index::engine::engine_test_support::built;
use ::index::engine::engine_test_support::put;
use super::measurement_phase::{MeasurementPhase, PhaseHook};
use super::measurement_stop::MeasurementStop;
use super::measurement_test_lock::probe;
use super::measurement_test_support::{database_of, database_reader, LONG};
use super::{ChangesSinceIndexOptions, PendingChangeCounts, PendingChangeReport};
use ::source_files::hash_content;
use ::source_files::ScanConfig;
use ::store::StoreBatch;
use ::store::StoreError;

#[test]
fn rit_absent_tracked_path_counts_as_removed_unless_left_out() {
    let (root, _writer) = built("count-left-out", &[("gone.rs", "pub fn gone() {}\n")]);
    std::fs::remove_file(root.join("gone.rs")).unwrap();
    let reader = database_reader(&database_of(&root));
    for (held, removed) in [(true, 1), (false, 0)] {
        let mut candidates = Vec::new();
        let counts = count_change_core(
            &root,
            &reader,
            &ScanConfig::default(),
            &|path| held || path != "gone.rs",
            |phase| -> Result<(), StoreError> {
                if let CountPhase::Candidate(path) = phase {
                    candidates.push(path.to_owned());
                }
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(counts.removed, removed, "held={held}");
        assert_eq!(candidates.len(), removed, "held={held}");
    }
}

#[test]
fn rit_classified_observes_applied_results_before_the_next_candidate() {
    let (root, _writer) = built(
        "count-completed-observation",
        &[("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")],
    );
    let completed = Mutex::new(Vec::new());
    let counts = count_change_core(
        &root,
        &database_reader(&database_of(&root)),
        &ScanConfig::default(),
        &|_| true,
        |phase| -> Result<(), StoreError> {
            match phase {
                CountPhase::Candidate("a.rs") => {
                    put(&root, "a.rs", "pub fn changed() {}\n");
                }
                CountPhase::Candidate("b.rs") => {
                    assert_eq!(completed.lock().unwrap().len(), 1);
                }
                CountPhase::Classified(path, counts) => {
                    completed.lock().unwrap().push((path.to_owned(), counts));
                }
                _ => {}
            }
            Ok(())
        },
    )
    .unwrap();
    let expected = PendingChangeCounts {
        modified: 1,
        ..Default::default()
    };
    assert_eq!(counts, expected);
    assert_eq!(
        *completed.lock().unwrap(),
        vec![("a.rs".into(), expected), ("b.rs".into(), expected)]
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_inline_and_worker_load_tracked_hashes_before_discovery() {
    let _probe = probe();
    for inline in [true, false] {
        let (root, writer) = built("count-tracked-first", &[("a.rs", "pub fn a() {}\n")]);
        let _end = super::measurement_test_support::EndMeasurements;
        let reader = database_reader(&database_of(&root));
        let mut record = writer.all_files().unwrap().remove(0);
        let updated = "pub fn changed() {}\n";
        put(&root, "a.rs", updated);
        record.content_hash = hash_content(updated);
        let hook: PhaseHook = Arc::new(move |phase: MeasurementPhase, _: &MeasurementStop| {
            if phase == MeasurementPhase::Discovery {
                writer
                    .write_batch(&StoreBatch {
                        files: &[record.clone()],
                        ..Default::default()
                    })
                    .unwrap();
            }
        });
        let counts = if inline {
            count_changes_since_index_with_phases(&root, &reader, &ScanConfig::default(), hook)
                .unwrap()
        } else {
            changes_since_index_with_phases(
                &root,
                &reader,
                &ChangesSinceIndexOptions {
                    timeout: LONG,
                    ..ChangesSinceIndexOptions::default()
                },
                hook,
            )
            .unwrap()
            .unwrap()
        };
        crate::end_freshness_measurements();
        assert_eq!(
            counts,
            PendingChangeReport { counts: PendingChangeCounts { modified: 1, ..Default::default() }, sparse_unread: false },
            "the pre-discovery hash was used"
        );
        assert_eq!(
            crate::count_pending_changes_report(&root, &reader, &ScanConfig::default(), None).unwrap(),
            PendingChangeReport { counts: PendingChangeCounts::default(), sparse_unread: false },
            "the writer's later hash is visible only to the next count"
        );
    }
}
