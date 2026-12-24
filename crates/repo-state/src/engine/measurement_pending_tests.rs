// codechi:test rit
use super::measurement_pending::MeasurementPending;
use super::PendingChangeCounts;
use ::store::StoreError;
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn settlement_is_first_wins_and_error_copies_keep_the_pinned_path_and_display() {
    let pending = MeasurementPending::new(Path::new("pinned/index.db").to_path_buf());
    pending.settle(Err(StoreError::ReadOnly));
    pending.settle(Ok(None));
    assert!(pending.stop.requested());
    assert!(matches!(pending.answer(), Err(StoreError::ReadOnly)));
    assert!(
        matches!(pending.answer(), Err(StoreError::Unreadable { path, reason })
        if path == Path::new("pinned/index.db") && reason == StoreError::ReadOnly.to_string())
    );
}

#[test]
fn answer_by_gives_the_settled_answer_or_not_read_in_time_once_its_own_bound_passes() {
    let counts = |added| PendingChangeCounts {
        added,
        ..Default::default()
    };
    let rows = [
        (
            "settled before the call",
            Some(counts(7)),
            Duration::from_secs(2),
            Duration::ZERO,
            Some(counts(7)),
        ),
        (
            "settled with the clock past the bound",
            Some(counts(9)),
            Duration::from_secs(2),
            Duration::from_secs(3),
            None,
        ),
        (
            "unsettled with the clock past the bound",
            None,
            Duration::from_secs(2),
            Duration::from_secs(3),
            None,
        ),
        (
            "unsettled with a zero bound",
            None,
            Duration::ZERO,
            Duration::ZERO,
            None,
        ),
    ];
    for (name, settled, timeout, past, expected) in rows {
        let pending = MeasurementPending::new(Path::new("pinned/index.db").to_path_buf());
        if let Some(earlier) = settled {
            pending.settle(Ok(Some(earlier)));
        }
        let start = Instant::now();
        let clock = move || start + past;
        assert_eq!(
            pending.answer_by(timeout, start, Instant::now(), &clock).unwrap(),
            expected,
            "{name}"
        );
        if settled.is_none() {
            assert!(
                !pending.stop.requested(),
                "{name}: the shared measurement is not stopped"
            );
            pending.settle(Ok(Some(counts(8))));
            assert_eq!(
                pending.answer().unwrap(),
                Some(counts(8)),
                "{name}: the measurement still settles for its starter"
            );
        }
    }
}
