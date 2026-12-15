#[test]
fn times_and_initial_counts() {
    use index_data::{IndexResult, ResolutionOutcome};
    for (count, scan) in [(0, 0.0), (3, 1.25), (usize::MAX, 0.5)] {
        let r = IndexResult::<()>::new(count, scan);
        assert_eq!((r.files_discovered, r.timings.scan_ms), (count, scan));
        assert!(!r.success && !r.cancelled && r.errors.is_empty() && r.warnings.is_empty());
        assert_eq!(
            [
                r.nodes_created,
                r.references_stored,
                r.edges_created,
                r.files_indexed,
                r.files_skipped,
                r.files_unsupported,
                r.files_errored
            ],
            [0; 7]
        );
        assert!(r.files_skipped_unsupported.is_none() && r.top_unsupported_extensions.is_none());
        assert!(matches!(r.resolution, ResolutionOutcome::NotRun { .. }));
    }
}
