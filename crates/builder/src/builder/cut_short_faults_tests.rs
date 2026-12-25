// codechi:test zut
use std::collections::HashMap;
use std::time::Duration;

use super::cut_short_faults::cut_short_faults;
use super::job_clock::JobClock;
use super::job_deadline_limit::JobDeadline;
use crate::{JobKind, QueuedJob};
use ::host_lock::fault_log::{Fault, FaultReason, RecordingFaultLog};

#[test]
fn each_running_job_left_by_a_stop_is_one_dead_process_line_unless_its_deadline_already_stopped_it() {
    let job = |id: &str, root: &str| QueuedJob {
        id: id.into(),
        kind: JobKind::ColdBuild,
        root: root.into(),
        folder: None,
        paths: vec![],
        also_roots: vec!["/also".into()],
        attempt: 0,
        not_before_ms: 0,
        graph: None,
    };
    let clock = |root: &str, started_ms, stop: Option<&str>| JobClock {
        kind: JobKind::ColdBuild,
        root: root.into(),
        started_ms,
        deadline: JobDeadline { limit: Duration::from_secs(600), setting: "CCTING_COLD_BUILD_DEADLINE_MS" },
        ended: false,
        stopped_ms: stop.map(|_| 1),
        stop: stop.map(str::to_owned),
    };
    let running = [job("cut", "/cut"), job("stopped", "/stopped"), job("unclocked", "/unclocked")];
    let clocks = HashMap::from([
        ("cut".to_string(), clock("/cut", 1_000, None)),
        ("stopped".to_string(), clock("/stopped", 1_000, Some("deadline"))),
    ]);
    let log = RecordingFaultLog::default();
    cut_short_faults(&running, &clocks, 121_000, &log);
    let cut = Fault { reason: FaultReason::DeadProcess, folder: "/cut".into(), lost: Duration::from_secs(120) };
    assert_eq!(log.faults(), vec![cut]);
    let idle = RecordingFaultLog::default();
    cut_short_faults(&[], &clocks, 121_000, &idle);
    assert!(idle.faults().is_empty(), "no running job, no line");
}
