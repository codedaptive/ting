// codechi:test zut
use crate::done::lineage::split_trailer;

#[test]
fn zut_split_trailer() {
    for (case, answer, expected) in [
        (
            "stderr marker",
            "out\n--- stderr ---\nerr\n--- exit 1 ---",
            ("out", "\n--- stderr ---\nerr\n--- exit 1 ---"),
        ),
        ("exit marker only", "out\nmore\n--- exit 0 ---", ("out\nmore", "\n--- exit 0 ---")),
        ("no marker", "out\nmore", ("out\nmore", "")),
    ] {
        assert_eq!(split_trailer(answer), expected, "{case}");
    }
}
