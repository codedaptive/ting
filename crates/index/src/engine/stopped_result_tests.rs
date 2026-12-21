// codechi:test zut
use std::sync::atomic::AtomicBool;

use super::stopped_result;

#[test]
fn stopped_before_sync_reports_no_work() {
    for (flag, expected) in [(None, false), (Some(false), false), (Some(true), true)] {
        let result = stopped_result(flag.map(AtomicBool::new).as_ref());
        assert_eq!(result.is_some(), expected, "flag={flag:?}");
        let Some(result) = result else { continue };
        assert!(result.cancelled && !result.success);
        assert!(result.extraction.cancelled && !result.extraction.success);
        assert_eq!(result.files_checked, 0);
        assert_eq!(result.extraction.files_discovered, 0);
        assert_eq!(result.extraction.files_indexed, 0);
        assert!(result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty());
        assert!(result.failed.is_empty() && result.warnings.is_empty());
    }
}
