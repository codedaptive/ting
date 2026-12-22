// codechi:test zut
use super::JobKind;

#[test]
fn open_sync_cold_build_and_seed_jobs_need_a_root_at_lease_time() {
    for (kind, expected) in [
        (JobKind::Sync, true),
        (JobKind::CatchUp, true),
        (JobKind::WatchSync, true),
        (JobKind::ColdBuild, true),
        (JobKind::Seed, true),
        (JobKind::Open, true),
        (JobKind::Teardown, false),
        (JobKind::Recover, false),
        (JobKind::Housekeeping, false),
        (JobKind::MaintainCleanUp, false),
        (JobKind::MaintainTruncateWal, false),
        (JobKind::MaintainRemoveGone, false),
        (JobKind::MaintainPins, false),
    ] {
        assert_eq!(kind.needs_root(), expected, "{kind:?}");
    }
}
