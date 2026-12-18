// codechi:test zut
use super::queue_test_support::job;
use super::{BuildSize::{Large, Small}, JobKind::*, QueuedJob, Runner};

#[test]
fn routes_by_kind_and_cold_build_size() {
    for (kind, size, expected) in [
        (ColdBuild, Large, Runner::Main),
        (ColdBuild, Small, Runner::Second),
        (MaintainCleanUp, Large, Runner::Main),
        (MaintainPins, Small, Runner::Main),
        (MaintainRemoveGone, Large, Runner::Main),
        (MaintainTruncateWal, Large, Runner::Main),
        (Open, Large, Runner::Second),
        (Seed, Large, Runner::Second),
        (Sync, Large, Runner::Second),
        (WatchSync, Large, Runner::Second),
        (CatchUp, Large, Runner::Second),
        (Recover, Large, Runner::Second),
        (Teardown, Large, Runner::Second),
        (Housekeeping, Large, Runner::Second),
    ] {
        assert_eq!(Runner::of(&QueuedJob { size, ..job("id", kind, "/r") }), expected, "{kind:?} {size:?}");
    }
}
