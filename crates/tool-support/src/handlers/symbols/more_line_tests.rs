// codechi:test zut
use super::more_line;

#[test]
fn more_line_by_total() {
    for (shown, total, expected) in [
        (1, 2, "- … +1 more; pass limit: 2 to show all."),
        (20, 100, "- … +80 more; pass limit: 100 to show all."),
        (
            1,
            101,
            "- … +100 more; pass limit: 100 for the most (the CLI --limit 101 shows all).",
        ),
    ] {
        assert_eq!(more_line(shown, total), expected, "{shown} of {total}");
    }
}
