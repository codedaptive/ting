// codechi:test zit
use super::{wal_verdict, SeedError};

#[test]
fn absent_and_empty_wals_are_accepted() {
    for (before, after) in [(None, None), (None, Some(0)), (Some(0), None), (Some(0), Some(0))] {
        assert!(wal_verdict(before, after).is_ok(), "{before:?} {after:?}");
    }
}

#[test]
fn nonempty_wal_is_busy_and_names_both_sizes() {
    for (before, after, first, second) in [
        (Some(17), Some(0), "17", "0"),
        (Some(0), Some(29), "0", "29"),
        (Some(17), Some(29), "17", "29"),
        (None, Some(29), "0", "29"),
        (Some(17), None, "17", "0"),
    ] {
        match wal_verdict(before, after) {
            Err(SeedError::SourceBusy(reason)) => {
                assert!(reason.contains(first), "{reason}");
                assert!(reason.contains(second), "{reason}");
            }
            _ => panic!("expected SourceBusy for {before:?} {after:?}"),
        }
    }
}
