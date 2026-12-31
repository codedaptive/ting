// codechi:test zut
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::check_deadlines::check_deadlines;
use super::job_clock::JobClock;
use super::job_deadline_limit::JobDeadline;
use crate::JobKind;
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};

#[test]
fn only_overdue_jobs_stop_and_grace_is_not_restarted() {
    let clock = |root: &str, started_ms| JobClock {
        kind: JobKind::CatchUp,
        root: root.into(),
        started_ms,
        deadline: JobDeadline { limit: Duration::from_millis(100), setting: "CCTING_CATCH_UP_DEADLINE_MS" },
        ended: false,
        stopped_ms: None,
        stop: None,
    };
    let mut clocks = HashMap::from([("old".into(), clock("/old", 10)), ("new".into(), clock("/new", 100))]);
    let flags = HashMap::from([
        ("old".into(), Arc::new(AtomicBool::new(false))),
        ("new".into(), Arc::new(AtomicBool::new(false))),
    ]);
    let grace = Duration::from_millis(30);
    let log = RecordingFaultLog::default();
    assert_eq!(check_deadlines(&mut clocks, &flags, 115, grace, &log), None);
    assert_eq!(clocks["old"].stopped_ms, Some(115));
    assert!(clocks["old"].stop.as_deref().unwrap().contains("deadline of 100 ms"));
    assert!(flags["old"].load(Ordering::Acquire));
    assert_eq!(clocks["new"].stopped_ms, None);
    assert_eq!(clocks["new"].stop, None);
    assert!(!flags["new"].load(Ordering::Acquire));
    assert_eq!(check_deadlines(&mut clocks, &flags, 144, grace, &log), None);
    assert_eq!(check_deadlines(&mut clocks, &flags, 146, grace, &log).as_deref(), Some("old"));
    assert!(clocks["old"].ended);
    assert_eq!(check_deadlines(&mut clocks, &flags, 147, grace, &log), None);
    let job_deadline = Fault { reason: FaultReason::JobDeadline, folder: "/old".into(), lost: Duration::from_millis(105) };
    assert_eq!(log.faults(), vec![job_deadline], "one line for the stopped job, none for the running one or the end");
}
