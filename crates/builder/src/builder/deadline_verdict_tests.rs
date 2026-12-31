// codechi:test zut
use std::time::Duration;

use super::deadline_action::DeadlineVerdict::*;
use super::deadline_verdict::deadline_verdict;
use super::job_clock::JobClock;
use super::job_deadline_limit::JobDeadline;
use crate::JobKind;

#[test]
fn count_from_lease_then_from_actual_stop() {
    for (now, stopped_ms, ended, expected) in [
        (999_999, None, false, Running),
        (1_599_999, None, false, Running),
        (1_600_000, None, false, Stop),
        (1_631_999, Some(1_602_000), false, Running),
        (1_632_000, Some(1_602_000), false, End),
        (1_632_001, Some(1_602_000), true, Running),
    ] {
        let clock = JobClock {
            kind: JobKind::Sync,
            root: "/p".into(),
            started_ms: 1_000_000,
            deadline: JobDeadline { limit: Duration::from_millis(600_000), setting: "CCTING_SYNC_DEADLINE_MS" },
            ended,
            stopped_ms,
            stop: None,
        };
        assert_eq!(deadline_verdict(&clock, now, Duration::from_secs(30)), expected, "{now}");
    }
}
