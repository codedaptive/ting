use super::jobs_ahead::jobs_ahead;
use super::queue_test_support::job;
use super::{BuildSize, JobKind, QueuedJob};

#[test]
fn counts_only_earlier_waiters_on_this_runner_in_class_then_fifo_order_even_when_blocked() {
    let waiting = [
        job("pins", JobKind::MaintainPins, "/m"),
        QueuedJob { size: BuildSize::Small, ..job("small", JobKind::ColdBuild, "/a") },
        QueuedJob { not_before_ms: 500, ..job("retry", JobKind::CatchUp, "/a") },
        job("large", JobKind::ColdBuild, "/b"),
        job("sync", JobKind::Sync, "/c"),
    ];
    for (id, expected) in [
        ("pins", Some(1)), ("small", Some(2)), ("retry", Some(0)), ("large", Some(0)),
        ("sync", Some(1)), ("main", None), ("missing", None),
    ] {
        assert_eq!(jobs_ahead(&waiting, id), expected, "{id}");
    }
}
