// codechi:test zit
use super::coalesce_target::coalesce_target;
use super::queue_test_support::job;
use super::{JobKind, QueuedJob, MAINTENANCE_ROOT};

#[test]
fn same_work_on_the_same_layer_coalesces() {
    for kind in [JobKind::Sync, JobKind::WatchSync, JobKind::CatchUp, JobKind::ColdBuild, JobKind::Seed, JobKind::Open, JobKind::Recover, JobKind::Teardown, JobKind::Housekeeping] {
        let waiting = [QueuedJob {
            folder: Some("index".into()),
            paths: vec!["old".into()],
            also_roots: vec!["/x".into(), "/y".into()],
            ..job("waiting", kind, "/root")
        }];
        for (label, candidate, expected) in [
            ("same set", QueuedJob { paths: vec!["new".into()], also_roots: vec!["/y".into(), "/x".into()], ..waiting[0].clone() }, Some("waiting")),
            ("different root", QueuedJob { root: "/other".into(), ..waiting[0].clone() }, None),
            ("different folder", QueuedJob { folder: None, ..waiting[0].clone() }, None),
            ("different kind", QueuedJob { kind: if kind == JobKind::Sync { JobKind::Seed } else { JobKind::Sync }, ..waiting[0].clone() }, None),
            ("different sources", QueuedJob { also_roots: vec!["/x".into()], ..waiting[0].clone() }, None),
        ] {
            assert_eq!(coalesce_target(&waiting, &candidate).map(|j| j.id.as_str()), expected, "{kind:?}: {label}");
        }
    }
}

#[test]
fn a_maintenance_job_never_coalesces_even_with_its_own_kind_on_its_root() {
    for kind in [JobKind::MaintainCleanUp, JobKind::MaintainTruncateWal, JobKind::MaintainRemoveGone, JobKind::MaintainPins] {
        let waiting = [job("m", kind, MAINTENANCE_ROOT)];
        assert!(coalesce_target(&waiting, &waiting[0]).is_none(), "{kind:?}");
    }
}
