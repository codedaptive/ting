use super::limit_hint;

#[test]
fn limit_hint_by_total() {
    for (total, expected) in [
        (2, "pass limit: 2 to show all."),
        (100, "pass limit: 100 to show all."),
        (101, "pass limit: 100 for the most (the CLI --limit 101 shows all)."),
    ] {
        assert_eq!(limit_hint(total), expected, "total {total}");
    }
}
