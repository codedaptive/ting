// codechi:test zut
use super::coalesce_target::coalesce_target;
use super::queue_test_support::job;
use super::{JobKind, QueuedJob};

#[test]
fn same_work_on_the_same_layer_coalesces() {
    for kind in [
        JobKind::Sync, JobKind::WatchSync, JobKind::CatchUp, JobKind::ColdBuild, JobKind::Seed,
        JobKind::Open, JobKind::Recover, JobKind::Teardown, JobKind::Housekeeping,
        JobKind::MaintainCleanUp, JobKind::MaintainTruncateWal, JobKind::MaintainRemoveGone, JobKind::MaintainPins,
    ] {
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
fn graph_jobs_coalesce_on_their_key_alone() {
    use super::queue_test_support::{graph_job, graph_target};
    let waiting = [
        graph_job("graph", JobKind::PrepareGraph, graph_target("/w", "main", "c1", Some("p"))),
        job("sync", JobKind::Sync, "/w"),
    ];
    for (label, candidate, expected) in [
        ("same key, other branch", graph_job("n", JobKind::PrepareGraph, graph_target("/w", "topic", "c1", Some("p"))), Some("graph")),
        ("same key, other folder", graph_job("n", JobKind::PrepareGraph, graph_target("/x", "main", "c1", Some("p"))), Some("graph")),
        ("same key, other graph kind", graph_job("n", JobKind::BuildRootGraph, graph_target("/w", "main", "c1", Some("p"))), Some("graph")),
        ("other commit", graph_job("n", JobKind::PrepareGraph, graph_target("/w", "main", "c2", Some("p"))), None),
        ("other parent", graph_job("n", JobKind::PrepareGraph, graph_target("/w", "main", "c1", None)), None),
        ("not a graph job on the same root", job("n", JobKind::PrepareGraph, "/w"), None),
        ("a sync of the same root", job("n", JobKind::Sync, "/w"), Some("sync")),
    ] {
        assert_eq!(coalesce_target(&waiting, &candidate).map(|j| j.id.as_str()), expected, "{label}");
    }
}
