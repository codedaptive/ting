// codechi:test zut
use std::time::Duration;

use super::job_deadline_limit::JobDeadline;
use super::stop_message::stop_message;
use crate::JobKind;

#[test]
fn whole_minutes_or_milliseconds() {
    for (kind, setting, ms, expected) in [
        (JobKind::Sync, "CCTING_SYNC_DEADLINE_MS", 600_000, "sync job stopped at its deadline of 10 minutes (CCTING_SYNC_DEADLINE_MS); the next sync finishes its work"),
        (JobKind::Sync, "CCTING_SYNC_DEADLINE_MS", 125, "sync job stopped at its deadline of 125 ms (CCTING_SYNC_DEADLINE_MS); the next sync finishes its work"),
        (JobKind::Open, "CCTING_CATCH_UP_DEADLINE_MS", 100, "open job stopped at its deadline of 100 ms (CCTING_CATCH_UP_DEADLINE_MS); the next open continues the layer from its kept work"),
    ] {
        let deadline = JobDeadline { limit: Duration::from_millis(ms), setting };
        assert_eq!(stop_message(kind, &deadline), expected, "{kind:?} {ms}");
    }
}
