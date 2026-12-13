use super::*;

#[test]
fn rit_public_driver_batch_worker_chunk_matrix_matches_sequential_rows_and_statistics() {
    crate::runner::run(&[&[
        ("batch_1", || check_matrix(1)),
        ("batch_7", || check_matrix(7)),
        ("batch_100", || check_matrix(100)),
    ]]);
}

fn check_matrix(batch: usize) {
    let baseline = mixed("matrix-sequential");
    let expected = sequential(&baseline, batch);
    assert_mixed(&baseline, &expected);
    let rows = snapshot(&baseline);
    for workers in [1, 2, 4] {
        for chunk in [1, 7, 10_000] {
            let t = mixed("matrix-parallel");
            let (actual, reports) = parallel(&t, workers, chunk, 0, batch);
            assert_eq!(
                actual, expected,
                "batch={batch} workers={workers} chunk={chunk}"
            );
            assert_eq!(snapshot(&t), rows);
            assert_progress(&reports, 4);
        }
    }
}

#[test]
fn rit_public_pooled_batches_match_sequential_rows_and_statistics() {
    // Both delivered batches reach the public driver's fixed 1,000-reference fan-out threshold.
    let baseline = calls("pooled-baseline", 2_000);
    let expected = sequential(&baseline, 1_000);
    assert_eq!(
        (expected.stats.total, expected.edges, expected.deleted),
        (2_000, 2_000, 2_000)
    );
    assert_eq!(
        (expected.parked, expected.counts.pending_references),
        (0, 0)
    );
    let rows = snapshot(&baseline);
    for workers in [2, 4] {
        for chunk in [1, 7, 10_000] {
            let t = calls("pooled-matrix", 2_000);
            let (actual, reports) = parallel(&t, workers, chunk, 0, 1_000);
            assert_eq!(actual, expected);
            assert_eq!(snapshot(&t), rows);
            assert_progress(&reports, 2_000);
        }
    }
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_public_driver_one_worker_and_gate_miss_match_sequential", || {
        let baseline = mixed("public-fallback-baseline");
        let expected = sequential(&baseline, 100);
        assert_mixed(&baseline, &expected);
        for (workers, minimum) in [(1, 0), (2, usize::MAX)] {
            let t = mixed("public-fallback");
            let (actual, _) = parallel(&t, workers, 1, minimum, 100);
            assert_eq!(actual, expected);
            assert_eq!(snapshot(&t), snapshot(&baseline));
        }
    }),
    ("rit_public_driver_large_initial_gate_preserves_rows_and_statistics", || {
        // min_refs gates initial startup only. This does not claim to observe adaptive pool starts.
        let baseline = calls("gate-baseline", 1_001);
        let expected = sequential(&baseline, 1_000);
        assert_eq!((expected.edges, expected.deleted), (1_001, 1_001));
        let t = calls("gate-miss", 1_001);
        let (actual, reports) = parallel(&t, 2, 7, usize::MAX, 1_000);
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t), snapshot(&baseline));
        assert_progress(&reports, 1_001);
    }),
];
