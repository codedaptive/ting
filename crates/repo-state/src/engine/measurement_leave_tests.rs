// codechi:test zit
use std::sync::atomic::Ordering;

use super::measurement_leave::MeasurementLeave;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::measurement_settlement;
use super::measurement_test_support::registered_pending;
use super::{PendingChangeCounts, PendingChangeReport};

#[test]
fn a_leave_settles_the_measurement_unknown_only_when_the_last_waiter_leaves_it_unsettled() {
    let counts = PendingChangeReport {
        counts: PendingChangeCounts { added: 4, ..Default::default() },
        sparse_unread: false,
    };
    let rows = [
        ("another waiter remains", 2, None, 1, 2, None),
        ("the last waiter leaves", 1, None, 0, 1, Some(None)),
        ("the last waiter leaves a settled measurement", 1, Some(counts), 0, 1, Some(Some(counts))),
    ];
    for (name, waiting, settled, left_waiting, published, answer) in rows {
        let registry = MeasurementRegistry::new();
        let (pending, _send) = registered_pending(&registry, "root", waiting);
        let (other, _other_send) = registered_pending(&registry, "other", 1);
        if let Some(earlier) = settled {
            measurement_settlement(&registry, &pending, Ok(Some(earlier)));
        }
        drop(MeasurementLeave {
            registry: &registry,
            pending: pending.clone(),
        });
        assert_eq!(
            pending.waiting.load(Ordering::SeqCst),
            left_waiting,
            "{name}"
        );
        assert_eq!(
            registry.state.lock().unwrap().pending.len(),
            published,
            "{name}"
        );
        assert_eq!(
            pending.settled_answer().map(Result::unwrap),
            answer,
            "{name}"
        );
        assert_eq!(pending.stop.requested(), answer.is_some(), "{name}");
        assert!(
            other.settled_answer().is_none(),
            "{name}: another root is untouched"
        );
    }
}
