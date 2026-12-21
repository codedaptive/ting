// codechi:test zut
use super::stopped_sync_result;

#[test]
fn stopped_before_sync_reports_no_work() {
    let result = stopped_sync_result();
    assert!(result.cancelled && !result.success);
    assert!(result.extraction.cancelled && !result.extraction.success);
    assert_eq!(result.files_checked, 0);
    assert_eq!(result.extraction.files_discovered, 0);
    assert_eq!(result.extraction.files_indexed, 0);
    assert!(result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty());
    assert!(result.failed.is_empty() && result.warnings.is_empty());
}
