// codechi:test zut
use super::pick_next::pick_next;
use super::queue_test_support::job;
use super::{JobKind::*, Lane, QueuedJob, Runner, MAINTENANCE_ROOT};

#[test]
fn leases_in_queue_order_skipping_blocked_jobs() {
    let cold = job("cold", ColdBuild, "/a");
    let sync = job("sync", Sync, "/a");
    let active = job("active", Sync, "/sibling");
    let seed = QueuedJob { also_roots: vec!["/a".into()], ..job("seed", Seed, "/d") };
    let alt = QueuedJob { folder: Some("alt".into()), ..seed.clone() };
    let retry = QueuedJob { not_before_ms: 50, ..job("retry", CatchUp, "/a") };
    let pins = job("pins", MaintainPins, MAINTENANCE_ROOT);
    let wal = job("wal", MaintainTruncateWal, "/a");
    let b = job("b", ColdBuild, "/b");
    let c = job("c", ColdBuild, "/c");
    let e = job("e", ColdBuild, "/e");
    let layer = job("layer", ColdBuild, "/layer");
    for (case, waiting, running, root, now, expected) in [
        ("source busy", vec![&seed, &alt], vec![&cold], "/d", 0, None),
        ("seed reading source", vec![&cold], vec![&seed], "/a", 0, None),
        ("fifo", vec![&cold, &sync], vec![], "/a", 0, Some(0)),
        ("backoff", vec![&retry, &cold], vec![], "/a", 49, Some(1)),
        ("retry due", vec![&retry, &cold], vec![], "/a", 50, Some(0)),
        ("global waiting", vec![&pins, &retry], vec![], MAINTENANCE_ROOT, 50, None),
        ("global busy", vec![&pins], vec![&sync], MAINTENANCE_ROOT, 0, None),
        ("not ready", vec![&pins, &retry], vec![], MAINTENANCE_ROOT, 49, Some(0)),
        ("local last", vec![&wal, &sync], vec![], "/a", 0, Some(1)),
        ("local independent", vec![&wal], vec![&b], "/a", 0, Some(0)),
        ("busy runner reserves nothing", vec![&cold, &b], vec![&active, &c, &e], "/b", 0, Some(1)),
        ("slots reserved", vec![&c, &e, &cold, &sync], vec![&b], "/a", 0, Some(3)),
        ("slot free", vec![&cold, &e], vec![&b, &c, &layer], "/a", 0, Some(0)),
        ("at cap", vec![&cold], vec![&b, &c, &e], "/a", 0, None),
        ("overlay uncapped", vec![&layer], vec![&b, &c, &e], "/layer", 0, Some(0)),
        ("repository at cap one", vec![&sync], vec![&active], "/a", 0, None),
        ("repository under cap two", vec![&sync], vec![&active], "/a", 0, Some(0)),
        ("other repository still free", vec![&b], vec![&active], "/b", 0, Some(0)),
    ] {
        let runner = |root: &str| Runner {
            repo: if root == "/sibling" { "/a".into() } else { root.into() },
            lane: if root == "/layer" { Lane::Overlay } else { Lane::Base },
            root: root.into(),
            folder: None,
        };
        let runners = waiting.iter().chain(&running).map(|j| (j.id.clone(), Runner { folder: j.folder.clone(), ..runner(&j.root) })).collect();
        let waiting: Vec<_> = waiting.into_iter().cloned().collect();
        let running: Vec<_> = running.into_iter().cloned().collect();
        let cap = if case == "repository at cap one" || case == "busy runner reserves nothing" { 1 } else { 2 };
        assert_eq!(pick_next(&waiting, &running, &runners, &runner(root), now, cap, |_| false), expected, "{case}");
    }
}

#[test]
fn graphs_of_one_repository_run_side_by_side_and_a_root_graph_takes_a_cold_slot() {
    use super::cold_build_slots::COLD_BUILD_SLOTS;
    use super::graph_runner::graph_runner;
    use super::queue_test_support::{graph_job, graph_target};
    let first = graph_job("first", PrepareGraph, graph_target("/w", "main", "c1", None));
    let second = graph_job("second", PrepareGraph, graph_target("/w", "main", "c2", None));
    let root = graph_job("root", BuildRootGraph, graph_target("/w", "main", "c3", None));
    let colds: Vec<QueuedJob> = (0..COLD_BUILD_SLOTS).map(|n| job(&format!("cold-{n}"), ColdBuild, &format!("/cold-{n}"))).collect();
    let all_colds: Vec<&QueuedJob> = colds.iter().collect();
    let one_free: Vec<&QueuedJob> = colds.iter().skip(1).collect();
    for (case, waiting, running, cap, expected) in [
        ("another graph beside a running one", vec![&second], vec![&first], 2, Some(0)),
        ("the repository at its layer cap", vec![&second], vec![&first], 1, None),
        ("every cold slot taken", vec![&root], all_colds.clone(), usize::MAX, None),
        ("a cold slot free", vec![&root], one_free.clone(), usize::MAX, Some(0)),
    ] {
        let runner_of = |job: &QueuedJob| match &job.graph {
            Some(target) => graph_runner(target),
            None => Runner { repo: job.root.clone(), lane: Lane::Base, root: job.root.clone(), folder: None },
        };
        let runners = waiting.iter().chain(&running).map(|j| (j.id.clone(), runner_of(j))).collect();
        let waiting: Vec<_> = waiting.into_iter().cloned().collect();
        let running: Vec<_> = running.into_iter().cloned().collect();
        assert_eq!(pick_next(&waiting, &running, &runners, &runner_of(&waiting[0]), 0, cap, |_| false), expected, "{case}");
    }
}
