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
    let running = [job("busy", Sync, "/one")];
    let waiting = [job("ahead", Sync, "/two"), job("target", Open, "/three")];
    for (cap, active, start, repo, expected) in [
        (1, 1, 0, "/repo", 1),
        (1, 1, 1, "/repo", 0),
        (2, 1, 0, "/repo", 1),
        (2, 0, 0, "/repo", 0),
        (1, 1, 0, "/elsewhere", 0),
    ] {
        let runners = waiting.iter().chain(&running).map(|job| {
            let repo = if job.id == "ahead" { repo } else { "/repo" };
            (job.id.clone(), Runner { repo: repo.into(), lane: Overlay, root: job.root.clone(), folder: None })
        }).collect();
        assert_eq!(
            jobs_ahead(&waiting[start..], &running[..active], &runners, cap, "target"),
            Some(expected), "cap={cap} active={active} start={start} repo={repo}"
        );
    }
}
