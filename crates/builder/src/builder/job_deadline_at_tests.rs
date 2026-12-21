// codechi:test zut
use std::collections::HashMap;
use std::time::Duration;

use super::job_clock::JobClock;
use super::job_deadline_at::job_deadline_at;
use super::job_deadline_limit::JobDeadline;
use crate::JobKind;

#[test]
fn job_deadline_at_uses_the_named_clock_and_saturates() {
    let clock = |started_ms, limit| JobClock {
        kind: JobKind::Open,
        root: String::new(),
        started_ms,
        deadline: JobDeadline { limit, setting: "" },
        ended: false,
        stopped_ms: None,
        stop: None,
    };
    let clocks = HashMap::from([
        ("layer".into(), clock(1_000, Duration::from_secs(1_200))),
        ("late".into(), clock(u64::MAX, Duration::from_millis(1))),
        ("long".into(), clock(0, Duration::MAX)),
    ]);
    for (id, expected) in [
        ("unknown", None),
        ("layer", Some(1_201_000)),
        ("late", Some(u64::MAX)),
        ("long", Some(u64::MAX)),
    ] {
        assert_eq!(job_deadline_at(&clocks, id), expected, "{id}");
    }
}
