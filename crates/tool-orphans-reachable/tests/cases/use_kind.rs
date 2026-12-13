use tool_orphans_reachable::reach::use_kind;

#[test]
fn test_callers_take_precedence_over_edge_kind() {
    for (kind, test, expected) in [
    ("calls", false, "call"),
    ("instantiates", false, "call"),
    ("references", false, "reference"),
    ("imports", false, "reference"),
    ("extends", false, "reference"),
    ("implements", false, "reference"),
    ("calls", true, "test"),
    ] {
        assert_eq!(use_kind(kind, test), expected, "{:?}", (kind, test));
    }
}
