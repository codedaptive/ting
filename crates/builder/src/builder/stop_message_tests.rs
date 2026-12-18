// codechi:test zut
use std::time::Duration;

use super::job_deadline_limit::JobDeadline;
use super::stop_message::stop_message;
use crate::JobKind;

#[test]
fn whole_minutes_or_milliseconds() {
    for (ms, expected) in [
        (600_000, "sync job stopped at its deadline of 10 minutes (CCTING_SYNC_DEADLINE_MS); the next sync finishes its work"),
        (125, "sync job stopped at its deadline of 125 ms (CCTING_SYNC_DEADLINE_MS); the next sync finishes its work"),
    ] {
        let deadline = JobDeadline { limit: Duration::from_millis(ms), setting: "CCTING_SYNC_DEADLINE_MS" };
        assert_eq!(stop_message(JobKind::Sync, &deadline), expected, "{ms}");
    }
}
