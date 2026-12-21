use super::JobKind;

#[test]
fn only_sync_jobs_need_a_root_at_lease_time() {
    for (kind, expected) in [
        (JobKind::Sync, true),
        (JobKind::CatchUp, true),
        (JobKind::WatchSync, true),
        (JobKind::ColdBuild, false),
        (JobKind::Seed, false),
        (JobKind::Open, false),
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
