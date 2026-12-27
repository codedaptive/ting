// codechi:test zit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::changes_since_index_report::changes_since_index_with_phases;
use super::measurement_phase::{MeasurementPhase, PhaseHook};
use super::measurement_test_lock::probe;
use super::measurement_test_support::{database_of, database_reader, EndMeasurements, LONG};
use super::{ChangesSinceIndexOptions, PendingChangeCounts};
use ::index::engine::engine_test_support::built;

#[test]
fn zit_a_fenced_index_is_measured_by_no_reader_until_the_fence_drops() {
    let _probe = probe();
    let (project, _writer) = built("fence-index", &[("a.rs", "pub fn a() {}\n")]);
    let _end = EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    let readers = Arc::new(AtomicUsize::new(0));
    let measure = || {
        let opened = readers.clone();
        let hook: PhaseHook = Arc::new(move |phase, _| {
            if phase == MeasurementPhase::Reader {
                opened.fetch_add(1, Ordering::SeqCst);
            }
        });
        let options = ChangesSinceIndexOptions {
            timeout: LONG,
            ..Default::default()
        };
        let answer =
            changes_since_index_with_phases(&root, &database_reader(&database), &options, hook);
        (answer.unwrap().map(|report| report.counts), readers.load(Ordering::SeqCst))
    };
    let fence = crate::fence_freshness_measurements(&database);
    assert_eq!(measure(), (None, 0));
    drop(fence);
    assert_eq!(measure(), (Some(PendingChangeCounts::default()), 1));
}
