use crate::scorecard::reason_kinds;

fn zut_reason_kinds() {
    for (case, text, want) in [
        ("ordered kinds", r#"{"completeness":{"reasons":[{"kind":"dynamic"},{"kind":"generated"}]}}"#, Some(vec!["dynamic".into(), "generated".into()])),
        ("empty", r#"{"completeness":{"reasons":[]}}"#, Some(vec![])),
        ("no completeness", r#"{"name":"a"}"#, None),
        ("text", "dynamic edges may be missing", None),
    ] {
        assert_eq!(reason_kinds(text), want, "{case}");
    }
}

case_table! {
    zut_reason_kinds,
}
