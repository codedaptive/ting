use super::jobs_ahead::jobs_ahead;
use super::queue_test_support::job;
use super::JobKind;

#[test]
fn counts_by_class_then_fifo_even_in_backoff() {
    let running = job("running", JobKind::ColdBuild, "/r");
    let mut waiting = [
        job("m1", JobKind::MaintainPins, "/a"),
        job("c1", JobKind::ColdBuild, "/b"),
        job("s1", JobKind::CatchUp, "/c"),
        job("m2", JobKind::MaintainCleanUp, "/d"),
        job("c2", JobKind::ColdBuild, "/e"),
        job("s2", JobKind::Sync, "/f"),
    ];
    waiting[2].not_before_ms = u64::MAX;
    for (id, busy, idle) in [
        ("s1", Some(1), Some(0)),
        ("s2", Some(2), Some(1)),
        ("c1", Some(3), Some(2)),
        ("c2", Some(4), Some(3)),
        ("m1", Some(5), Some(4)),
        ("m2", Some(6), Some(5)),
        ("running", None, None),
        ("unknown", None, None),
    ] {
        assert_eq!(jobs_ahead(Some(&running), &waiting, id), busy, "busy {id}");
        assert_eq!(jobs_ahead(None, &waiting, id), idle, "idle {id}");
    }
}
