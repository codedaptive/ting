// codechi:test zut
use super::cold_builds_ahead::cold_builds_ahead;
use super::queue_test_support::job;
use super::{JobKind::*, Lane::*, Runner};

#[test]
fn counts_earlier_slot_builds_on_other_builders_for_a_slot_build_only() {
    let waiting = [
        job("b1", ColdBuild, "/b"),
        job("wal", MaintainTruncateWal, "/a"),
        job("a1", ColdBuild, "/a"),
        job("c1", CatchUp, "/c"),
        job("layer", ColdBuild, "/d"),
        job("sync", Sync, "/a"),
        job("a2", ColdBuild, "/a"),
        job("bare", ColdBuild, "/e"),
    ];
    let base = |repo: &str| Runner { repo: repo.into(), lane: Base, root: repo.into(), folder: None };
    let runners = [
        ("b1".into(), base("/b")), ("wal".into(), base("/a")), ("a1".into(), base("/a")),
        ("c1".into(), base("/c")), ("layer".into(), Runner { repo: "/a".into(), lane: Overlay, root: "/d".into(), folder: None }),
        ("sync".into(), base("/a")), ("a2".into(), base("/a")),
    ].into();
    for (id, expected) in [
        ("b1", Some(0)), ("a1", Some(1)), ("c1", Some(0)), ("layer", Some(0)),
        ("sync", Some(0)), ("a2", Some(1)), ("bare", Some(0)), ("wal", Some(0)), ("missing", None),
    ] {
        assert_eq!(cold_builds_ahead(&waiting, &runners, id), expected, "{id}");
    }
}
