// codechi:test zut
use super::jobs_ahead::jobs_ahead;
use super::queue_test_support::job;
use super::{JobKind::*, Lane::*, Runner};

#[test]
fn counts_fifo_on_the_lane_and_earlier_slot_builds_elsewhere_once() {
    let waiting = [
        job("wal", MaintainTruncateWal, "/a"),
        job("first", ColdBuild, "/a"),
        job("other", ColdBuild, "/b"),
        job("layer", ColdBuild, "/c"),
        job("sync", Sync, "/a"),
        job("last", ColdBuild, "/a"),
    ];
    let a = Runner { repo: "/a".into(), lane: Base, root: "/a".into(), folder: None };
    let runners = [
        ("wal".into(), a.clone()), ("first".into(), a.clone()),
        ("other".into(), Runner { repo: "/b".into(), lane: Base, root: "/b".into(), folder: None }),
        ("layer".into(), Runner { repo: "/a".into(), lane: Overlay, root: "/c".into(), folder: None }),
        ("sync".into(), a.clone()), ("last".into(), a.clone()), ("running".into(), a),
    ].into();
    for (id, expected) in [
        ("wal", Some(3)), ("first", Some(0)), ("other", Some(1)), ("layer", Some(0)),
        ("sync", Some(1)), ("last", Some(3)), ("running", None), ("missing", None),
    ] {
        assert_eq!(jobs_ahead(&waiting, &[], &runners, waiting.len(), id), expected, "{id}");
    }
}

#[test]
fn counts_other_layers_that_take_the_remaining_slots() {
    let busy = job("busy", Sync, "/one");
    let ahead = job("ahead", Sync, "/two");
    let target = job("target", Open, "/three");
    let own = job("own", Sync, "/three");
    let foreign = job("foreign", Sync, "/elsewhere");
    let cold = job("cold", ColdBuild, "/two");
    let build = job("build", ColdBuild, "/three");
    for (cap, active, waiting, expected) in [
        (1, Some(&busy), vec![&ahead, &target], 1),
        (1, Some(&busy), vec![&target], 0),
        (2, Some(&busy), vec![&ahead, &target], 1),
        (2, None, vec![&ahead, &target], 0),
        (1, Some(&busy), vec![&foreign, &target], 0),
        (1, None, vec![&cold, &build], 1),
        (2, Some(&own), vec![&ahead, &target], 1),
        (1, Some(&busy), vec![&own, &ahead, &target], 2),
    ] {
        let waiting: Vec<_> = waiting.into_iter().cloned().collect();
        let running: Vec<_> = active.into_iter().cloned().collect();
        let runners = waiting.iter().chain(&running).map(|job| {
            let repo = if job == &foreign { "/elsewhere" } else { "/repo" };
            let lane = if job.kind == ColdBuild { Base } else { Overlay };
            (job.id.clone(), Runner { repo: repo.into(), lane, root: job.root.clone(), folder: None })
        }).collect();
        assert_eq!(
            jobs_ahead(&waiting, &running, &runners, cap, &waiting.last().unwrap().id),
            Some(expected), "cap={cap} running={running:?} waiting={waiting:?}"
        );
    }
}
