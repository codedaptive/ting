// codechi:test zut
use super::failed_over::failed_over;

#[test]
fn failed_over_requires_matching_known_revisions() {
    for (failed, chain, expected) in [
        (Some("7"), Some("7"), true),
        (Some("7"), Some("8"), false),
        (Some("7/5"), Some("7/6"), false),
        (None, Some("7"), false),
        (Some("7"), None, false),
        (None, None, false),
    ] {
        assert_eq!(failed_over(failed, chain), expected, "failed={failed:?}, chain={chain:?}");
    }
}
