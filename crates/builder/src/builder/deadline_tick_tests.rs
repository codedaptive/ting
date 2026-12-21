// codechi:test zut
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::deadline_tick::deadline_tick;
use super::job_clock::JobClock;
use super::job_deadline_limit::JobDeadline;
use crate::JobKind;
use ::host_lock::fault_log::RecordingFaultLog;

#[test]
fn only_the_overdue_jobs_worker_ends() {
    for (kind, worker, expected, exit) in [
        (JobKind::ColdBuild, true, 1, false),
        (JobKind::ColdBuild, false, 0, true),
        (JobKind::Sync, false, 0, true),
    ] {
        let kills = Arc::new(AtomicUsize::new(0));
        let mut workers: HashMap<String, Box<dyn Fn() + Send>> = HashMap::new();
        if worker {
            let kills = kills.clone();
            workers.insert("late".into(), Box::new(move || {
                kills.fetch_add(1, Ordering::Relaxed);
            }));
        }
        workers.insert("other".into(), Box::new(|| panic!("another worker ended")));
        let clock = JobClock {
            kind,
            root: "/late".into(),
            started_ms: 0,
            deadline: JobDeadline { limit: Duration::from_millis(100), setting: "" },
            stopped_ms: Some(100),
            stop: Some("deadline".into()),
            ended: false,
        };
        let mut clocks = HashMap::from([("late".into(), clock)]);
        let log = RecordingFaultLog::default();
        let mut deadline_exit = None;
        let mut tick = |now| deadline_tick(
            &mut clocks, &HashMap::new(), &workers, &mut deadline_exit, now, Duration::from_millis(30), &log,
        );
        assert!(tick(129).is_none());
        assert_eq!(kills.load(Ordering::Relaxed), 0);
        let (id, message, failure) = tick(130).unwrap();
        assert_eq!(failure.is_some(), exit);
        assert_eq!(id, "late");
        assert!(tick(131).is_none());
        assert_eq!(deadline_exit, exit.then_some(message), "{kind:?} worker={worker}");
        assert!(clocks["late"].ended);
        assert_eq!(kills.load(Ordering::Relaxed), expected);
    }
}
