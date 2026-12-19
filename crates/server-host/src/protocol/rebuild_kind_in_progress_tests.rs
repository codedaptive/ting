// codechi:test zut
use super::rebuild_kind_in_progress::rebuild_kind_in_progress;
use ::host_lock::writer::RebuildInProgress::*;

#[test]
fn zut_rebuild_kind_in_progress_counts_a_busy_read_as_a_rebuild() {
    for (case, kind, expected) in [
        ("no lock", None, false),
        ("first build", Some(FirstBuild), false),
        ("over a finished index", Some(OverFinishedIndex), true),
        ("write count not read in time", Some(NotReadInTime), true),
    ] {
        assert_eq!(rebuild_kind_in_progress(kind), expected, "{case}");
    }
}
