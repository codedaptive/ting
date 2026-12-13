use crate::done::completeness::completeness_line_details;

fn zut_completeness_line_details() {
    for (line, expected) in [
        ("Complete.", Some(vec![])),
        (
            "May be missing edges: 3 unresolved references named parse",
            Some(vec!["3 unresolved references named parse"]),
        ),
        (
            "May be missing edges: 2 edges bound by name only; cut short by depth 2",
            Some(vec!["2 edges bound by name only", "cut short by depth 2"]),
        ),
        ("Complete", None),
        ("complete.", None),
        ("May be missing edges", None),
        ("Index: abc write 1", None),
    ] {
        assert_eq!(completeness_line_details(line), expected, "{line}");
    }
}

case_table! {
    zut_completeness_line_details,
}
