// codechi:test zut
use super::JobKind;

#[test]
fn only_a_cold_build_and_a_root_graph_from_nothing_are_in_the_cold_class() {
    for kind in [JobKind::ColdBuild, JobKind::BuildRootGraph] {
        assert!(kind.is_cold(), "{kind:?} is a COLD-class job");
    }
    let sync_class = [
        JobKind::Sync,
        JobKind::CatchUp,
        JobKind::WatchSync,
        JobKind::Seed,
        JobKind::Recover,
        JobKind::Open,
        JobKind::Teardown,
        JobKind::Housekeeping,
        JobKind::PrepareGraph,
    ];
    for kind in sync_class {
        assert!(!kind.is_cold(), "{kind:?} is a SYNC-class job");
    }
}
