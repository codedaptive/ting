// codechi:test zut
use std::time::Duration;

use super::job_deadline::job_deadline;
use super::BuilderTimings;
use crate::JobKind::*;

#[test]
fn every_kind_uses_its_deadline_class() {
    let timings = BuilderTimings {
        cold_build_deadline: Duration::from_millis(91),
        catch_up_deadline: Duration::from_millis(42),
        sync_deadline: Duration::from_millis(13),
        ..BuilderTimings::default()
    };
    let other = "CCTING_CATCH_UP_DEADLINE_MS";
    for (kind, ms, setting) in [
        (ColdBuild, 91, "CCTING_COLD_BUILD_DEADLINE_MS"),
        (BuildRootGraph, 91, "CCTING_COLD_BUILD_DEADLINE_MS"),
        (PrepareGraph, 42, other),
        (Sync, 13, "CCTING_SYNC_DEADLINE_MS"),
        (WatchSync, 13, "CCTING_SYNC_DEADLINE_MS"),
        (Seed, 42, other),
        (CatchUp, 42, other),
        (Recover, 42, other),
        (Open, 42, other),
        (Teardown, 42, other),
        (Housekeeping, 42, other),
        (MaintainCleanUp, 42, other),
        (MaintainTruncateWal, 42, other),
        (MaintainRemoveGone, 42, other),
        (MaintainPins, 42, other),
    ] {
        let deadline = job_deadline(kind, &timings);
        assert_eq!((deadline.limit, deadline.setting), (Duration::from_millis(ms), setting), "{kind:?}");
    }
}
