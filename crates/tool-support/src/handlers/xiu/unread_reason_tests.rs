// codechi:test zut
use super::Unread;

#[test]
fn unread_reason_distinguishes_exclusion_from_uncertainty() {
    for (kind, expected) in [
        (Unread::LeftOut, "Ting does not index this file: it is ignored, excluded, or not in a language Ting parses."),
        (Unread::Unknown, "not read: version control did not answer whether the sparse folder holds this path"),
    ] {
        assert_eq!(kind.reason(), expected, "{kind:?}");
    }
}
