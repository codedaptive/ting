// codechi:test zit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};

use super::measurement_leave::MeasurementLeave;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::measurement_settlement;
use super::measurement_test_support::{registered_pending, LIMIT};
use super::measurement_wait::measurement_wait;
use super::{PendingChangeCounts, PendingChangeReport};

#[derive(Clone, Copy)]
enum Past {
    Never,
    Always,
    AfterFirst,
    OnceSettled,
}

fn counts(added: usize) -> PendingChangeReport {
    PendingChangeReport {
        counts: PendingChangeCounts { added, ..Default::default() },
        sparse_unread: false,
    }
}

#[test]
fn a_wait_answers_by_its_own_bound_and_leaves_the_measurement_to_the_waiters_with_time() {
    let long = Duration::from_secs(60);
    let rows = [
        ("settled at first look within the bound", Some(7), 0, None, long, Past::Never, Some(7), Some(Some(7)), 0),
        ("settled at first look past the bound", Some(9), 0, None, long, Past::Always, Some(9), Some(Some(9)), 0),
        ("settled at first look with a zero bound", Some(10), 0, None, Duration::ZERO, Past::Never, Some(10), Some(Some(10)), 0),
        ("unsettled past the bound with another waiter", None, 1, None, long, Past::Always, None, None, 1),
        ("unsettled with a zero bound and another waiter", None, 1, None, Duration::ZERO, Past::Never, None, None, 1),
        ("a final answer arriving within the bound", None, 1, Some(11), long, Past::Never, Some(11), Some(Some(11)), 0),
        ("a final answer arriving after the bound", None, 1, Some(12), long, Past::OnceSettled, None, Some(Some(12)), 0),
        ("the last waiter leaving unsettled", None, 0, None, long, Past::AfterFirst, None, Some(None), 0),
    ];
    for (name, settled, others, sends, timeout, past, expected, after, published) in rows {
        let registry = MeasurementRegistry::new();
        let (pending, send) = registered_pending(&registry, "root", others + 1);
        if let Some(added) = settled {
            measurement_settlement(&registry, &pending, Ok(Some(counts(added))));
        }
        let (done, stopped) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            match sends {
                Some(added) => {
                    let _ = send.send(Ok(Some(counts(added))));
                }
                None => while send.send(Ok(None)).is_ok() {},
            }
            let _ = done.send(());
        });
        let start = Instant::now();
        let calls = AtomicUsize::new(0);
        let late = start + Duration::from_secs(120);
        let clock = || match past {
            Past::Never => start,
            Past::Always => late,
            Past::AfterFirst if calls.fetch_add(1, Ordering::SeqCst) == 0 => start,
            Past::AfterFirst => late,
            Past::OnceSettled if pending.stop.requested() => late,
            Past::OnceSettled => start,
        };
        let waiter = MeasurementLeave {
            registry: &registry,
            pending: pending.clone(),
        };
        let answer = measurement_wait(waiter, timeout, start, Instant::now(), &clock);
        assert_eq!(answer.unwrap(), expected.map(counts), "{name}");
        assert_eq!(pending.waiting.load(Ordering::SeqCst), others, "{name}");
        assert_eq!(
            pending.settled_answer().map(Result::unwrap),
            after.map(|answer| answer.map(counts)),
            "{name}"
        );
        assert_eq!(
            registry.state.lock().unwrap().pending.len(),
            published,
            "{name}"
        );
        if after.is_some() {
            assert!(stopped.recv_timeout(LIMIT).is_ok(), "{name}: the worker stops");
        } else {
            assert_eq!(stopped.try_recv(), Err(TryRecvError::Empty), "{name}: the worker runs on");
            pending.settle(Ok(None));
        }
        worker.join().unwrap();
    }
}
