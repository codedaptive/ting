use std::time::UNIX_EPOCH;

use super::marker_stamp::MarkerStamp::{self, Revision, Stat};

#[test]
fn a_stamp_equals_only_the_same_kind_with_the_same_state() {
    let revision = |id: &str| Revision(Some(id.to_string()));
    let rows: [(&str, MarkerStamp, MarkerStamp, bool); 5] = [
        ("same revision", revision("head1"), revision("head1"), true),
        ("another revision", revision("head1"), revision("head2"), false),
        ("a revision that became unreadable", revision("head1"), Revision(None), false),
        ("left out, then held", revision("head1"), Stat(Some((UNIX_EPOCH, 21))), false),
        ("unreadable head, then held and absent", Revision(None), Stat(None), false),
    ];
    for (row, before, after, equal) in rows {
        assert_eq!(before == after, equal, "{row}");
    }
}
