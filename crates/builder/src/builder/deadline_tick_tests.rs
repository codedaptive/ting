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
    for (kind, expected) in [(JobKind::ColdBuild, 1), (JobKind::Sync, 0)] {
        let kills = Arc::new(AtomicUsize::new(0));
        let mut workers: HashMap<String, Box<dyn Fn() + Send>> = HashMap::new();
        if kind == JobKind::ColdBuild {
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
        let mut tick = |now| deadline_tick(&mut clocks, &HashMap::new(), &workers, now, Duration::from_millis(30), &log);
        assert!(tick(129).is_none());
        assert_eq!(kills.load(Ordering::Relaxed), 0);
        let (fault_kind, root, _) = tick(130).unwrap();
        assert_eq!((fault_kind, root.as_str()), (kind, "/late"));
        assert!(tick(131).is_none());
        assert_eq!(kills.load(Ordering::Relaxed), expected);
    }
}
