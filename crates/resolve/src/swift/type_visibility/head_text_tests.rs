// codechi:test rit
use super::head_text::head_text;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn from_the_start_column_then_more_lines_up_to_the_end_line() {
    let lines: Vec<String> = ["x; struct A:", "  P,", "  Q {", "}", "after"]
        .iter()
        .map(|l| l.to_string())
        .collect();
    let mut n = node(
        "n",
        NodeKind::Struct,
        "A",
        "A",
        "A.swift",
        Language::Swift,
        1,
    );
    n.start_column = 3;
    n.end_line = 4;
    assert_eq!(head_text(&lines, &n, 1), "struct A:   P,");
    assert_eq!(head_text(&lines, &n, 9), "struct A:   P,   Q { }");
    assert_eq!(head_text(&lines, &n, 0), "struct A:");
}
