// codechi:test zut
use super::{rebuild_kind_of_count, RebuildInProgress::*};

#[test]
fn rebuild_kind_of_count_maps_each_read() {
    for (case, count, expected) in [
        ("no job finished", Ok(0), FirstBuild),
        ("a job finished", Ok(3), OverFinishedIndex),
        ("busy past the timeout", Err("busy"), NotReadInTime),
        ("unreadable", Err("disk I/O error"), OverFinishedIndex),
    ] {
        assert_eq!(rebuild_kind_of_count(count, |e: &&str| *e == "busy"), expected, "{case}");
    }
}
