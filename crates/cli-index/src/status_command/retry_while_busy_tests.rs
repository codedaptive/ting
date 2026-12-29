// codechi:test zut
use super::retry_while_busy::retry_while_busy;
use ::server_core::deadline::{Clock, Deadline};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct FakeClock(Mutex<Instant>);

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        let mut now = self.0.lock().unwrap();
        let current = *now;
        *now += Duration::from_secs(1);
        current
    }
}

#[test]
fn retries_only_busy_reads_with_time_remaining() {
    let bounded = || {
        Deadline::after(Arc::new(FakeClock(Mutex::new(Instant::now()))), Duration::from_secs(3))
    };
    for (case, deadline, script, expected, expected_reads, initial_seen_busy, expected_seen_busy) in [
        ("success", bounded(), vec![Ok(7)], Some(Ok(7)), 1..=1, false, false),
        ("released", bounded(), vec![Err("busy"), Ok(8)], Some(Ok(8)), 2..=2, false, true),
        ("other error", bounded(), vec![Err("missing")], Some(Err("missing")), 1..=1, false, false),
        ("still busy", bounded(), vec![Err("busy"); 3], None, 2..=usize::MAX, false, true),
        ("unbounded", Deadline::unbounded(), vec![Err("busy")], None, 1..=1, false, true),
        ("already seen", bounded(), vec![Ok(7)], Some(Ok(7)), 1..=1, true, true),
    ] {
        let seen_busy = AtomicBool::new(initial_seen_busy);
        let mut script = script.into_iter();
        let mut reads = 0;
        let result = retry_while_busy(
            &deadline,
            || {},
            || {
                reads += 1;
                script.next().expect(case)
            },
            |error| *error == "busy",
            &seen_busy,
        );
        assert_eq!(seen_busy.load(Ordering::SeqCst), expected_seen_busy, "{case}");
        assert_eq!(result, expected, "{case}");
        assert!(expected_reads.contains(&reads), "{case}: {reads} reads");
    }
}
