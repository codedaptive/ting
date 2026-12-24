// codechi:test rit
use super::measurement_pending::MeasurementPending;
use super::PendingChangeCounts;
use ::store::StoreError;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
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
fn answer_by_returns_an_answer_settled_at_first_look_whatever_its_bound_and_not_read_in_time_for_an_unsettled_one_past_it() {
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
            "already settled with the clock past the bound: returned",
            Some(counts(9)),
            Duration::from_secs(2),
            Duration::from_secs(3),
            Some(counts(9)),
        ),
        (
            "zero bound, answer already settled: returned",
            Some(counts(10)),
            Duration::ZERO,
            Duration::ZERO,
            Some(counts(10)),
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

#[test]
fn answer_by_answers_not_read_in_time_when_the_answer_settles_after_its_own_bound() {
    let pending = MeasurementPending::new(Path::new("pinned/index.db").to_path_buf());
    let late = PendingChangeCounts {
        added: 11,
        ..Default::default()
    };
    let start = Instant::now();
    let samples = AtomicU64::new(0);
    let clock = || {
        if samples.fetch_add(1, Ordering::SeqCst) == 0 {
            return start;
        }
        pending.settle(Ok(Some(late)));
        start + Duration::from_secs(3)
    };
    assert_eq!(
        pending
            .answer_by(Duration::from_secs(2), start, Instant::now(), &clock)
            .unwrap(),
        None
    );
    assert_eq!(pending.answer().unwrap(), Some(late));
}
