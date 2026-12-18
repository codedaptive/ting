// codechi:test zut
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::check_deadlines::check_deadlines;
use super::job_clock::JobClock;
use super::job_deadline_limit::JobDeadline;
use crate::JobKind;

#[test]
fn only_overdue_jobs_stop_and_grace_is_not_restarted() {
    let clock = |started_ms| JobClock {
        kind: JobKind::Seed,
        root: "/r".into(),
        started_ms,
        deadline: JobDeadline { limit: Duration::from_millis(100), setting: "CCTING_CATCH_UP_DEADLINE_MS" },
        stopped_ms: None,
        stop: None,
    };
    let mut clocks = HashMap::from([("old".into(), clock(10)), ("new".into(), clock(100))]);
    let flags = HashMap::from([
        ("old".into(), Arc::new(AtomicBool::new(false))),
        ("new".into(), Arc::new(AtomicBool::new(false))),
    ]);
    let grace = Duration::from_millis(30);
    assert_eq!(check_deadlines(&mut clocks, &flags, 115, grace), None);
    assert_eq!(clocks["old"].stopped_ms, Some(115));
    assert!(clocks["old"].stop.as_deref().unwrap().contains("deadline of 100 ms"));
    assert!(flags["old"].load(Ordering::Acquire));
    assert_eq!(clocks["new"].stopped_ms, None);
    assert_eq!(clocks["new"].stop, None);
    assert!(!flags["new"].load(Ordering::Acquire));
    assert_eq!(check_deadlines(&mut clocks, &flags, 144, grace), None);
    assert_eq!(check_deadlines(&mut clocks, &flags, 146, grace).as_deref(), Some("old"));
}
