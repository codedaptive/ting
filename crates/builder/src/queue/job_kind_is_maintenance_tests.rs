// codechi:test zit
use super::JobKind;

const MAINTENANCE: [JobKind; 4] = [
    JobKind::MaintainCleanUp,
    JobKind::MaintainTruncateWal,
    JobKind::MaintainRemoveGone,
    JobKind::MaintainPins,
];

#[test]
fn the_four_maintenance_kinds_are_in_the_maintenance_class_and_not_cold() {
    for kind in MAINTENANCE {
        assert!(kind.is_maintenance(), "{kind:?} is a maintenance job");
        assert!(!kind.is_cold(), "{kind:?} is not a COLD-class job");
    }
}

#[test]
fn no_other_kind_is_maintenance() {
    let others = [
        JobKind::Sync,
        JobKind::CatchUp,
        JobKind::WatchSync,
        JobKind::Seed,
        JobKind::ColdBuild,
        JobKind::Recover,
        JobKind::Open,
        JobKind::Teardown,
        JobKind::Housekeeping,
    ];
    for kind in others {
        assert!(!kind.is_maintenance(), "{kind:?} is not a maintenance job");
    }
}
