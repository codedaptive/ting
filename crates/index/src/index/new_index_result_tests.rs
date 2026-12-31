// codechi:test zit
use super::new_index_result::new_index_result;
use super::ResolutionOutcome;

#[test]
fn starts_with_its_files_and_scan_time_and_nothing_else() {
    let result = new_index_result(4, 1.5);
    assert_eq!((result.files_discovered, result.timings.scan_ms), (4, 1.5));
    assert!(!result.success && !result.cancelled);
    assert_eq!(
        (result.files_indexed, result.nodes_created, result.edges_created, result.references_stored),
        (0, 0, 0, 0)
    );
    assert!(result.errors.is_empty() && result.warnings.is_empty());
    assert_eq!(result.resolution, ResolutionOutcome::NotRun { reason: String::new() });
    assert_eq!(result.timings.total_ms, 0.0);
}

#[test]
fn unsupported_summary_starts_without_a_summary() {
    let result = new_index_result(4, 1.5);
    assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
}
