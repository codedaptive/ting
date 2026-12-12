// codechi:test zit
use super::pick_next::pick_next;
use super::queue_test_support::job;
use super::{BuildSize, JobKind, QueuedJob, Runner::{Main, Second}};

#[test]
fn picks_the_first_ready_unblocked_job_in_runner_order() {
    let large = job("large", JobKind::ColdBuild, "/a");
    let small = QueuedJob { size: BuildSize::Small, ..job("small", JobKind::ColdBuild, "/b") };
    let sync = job("sync", JobKind::Sync, "/c");
    let seed = QueuedJob { also_roots: vec!["/a".into()], ..job("seed", JobKind::Seed, "/d") };
    let other_folder = QueuedJob { folder: Some("alt".into()), ..seed.clone() };
    let retry = QueuedJob { not_before_ms: 50, ..job("retry", JobKind::CatchUp, "/e") };
    let maintenance = job("pins", JobKind::MaintainPins, "/m");
    let rows = [
        ("source busy", vec![&seed], Some(&large), Second, 0, None),
        ("seed reading source", vec![&large], Some(&seed), Main, 0, None),
        ("skip blocked seed", vec![&seed, &other_folder], Some(&large), Second, 0, Some(1)),
        ("sync FIFO", vec![&small, &sync, &seed], None, Second, 0, Some(1)),
        ("small ready", vec![&retry, &small], Some(&large), Second, 49, Some(1)),
        ("retry due", vec![&retry, &small], None, Second, 50, Some(0)),
        ("waiting sync", vec![&maintenance, &retry], None, Main, 50, None),
        ("waiting small", vec![&maintenance, &small], None, Main, 0, None),
        ("busy sync", vec![&maintenance], Some(&sync), Main, 0, None),
        ("catch-up in backoff", vec![&maintenance, &retry], None, Main, 49, Some(0)),
        ("retry due beside maintenance", vec![&maintenance, &retry], None, Second, 50, Some(1)),
        ("maintenance FIFO", vec![&maintenance, &maintenance, &retry], None, Main, 49, Some(0)),
        ("cold FIFO", vec![&maintenance, &large, &large], None, Main, 0, Some(1)),
        ("maintenance already running", vec![&sync], Some(&maintenance), Second, 0, Some(0)),
    ];
    for (name, waiting, running, runner, now, expected) in rows {
        let jobs: Vec<_> = waiting.into_iter().cloned().collect();
        assert_eq!(pick_next(&jobs, running.cloned().as_slice(), runner, now), expected, "{name}");
    }
}
