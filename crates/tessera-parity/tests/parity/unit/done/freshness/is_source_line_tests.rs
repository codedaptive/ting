use crate::done::freshness::is_source_line;

fn zut_is_source_line() {
    for (case, line, expected) in [
        ("a numbered source line", "385\tfunc parityEditProbe(home: URL) -> String {", true),
        ("an empty numbered line", "12\t", true),
        ("a relationship line", "- parityEditProbe → removeState", false),
        ("a trail line", "**Calls →** removeState (a.swift:135)", false),
        ("a tab after words", "Index\tx", false),
        ("a tab at the start", "\tx", false),
    ] {
        assert_eq!(is_source_line(line), expected, "{case}");
    }
}

case_table! {
    zut_is_source_line,
}
