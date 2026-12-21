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
