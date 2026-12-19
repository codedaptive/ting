// codechi:test rit
use super::open_failure_reason::open_failure_reason;
use ::server_core::protocol::{ToolContent, ToolResult};
use ::tool_support::handlers::OPEN_FAILURE_GUIDANCE;

fn answer(texts: &[String], is_error: bool) -> ToolResult {
    ToolResult {
        content: texts
            .iter()
            .map(|text| ToolContent {
                kind: "text".to_string(),
                text: text.clone(),
            })
            .collect(),
        is_error,
        ..Default::default()
    }
}

#[test]
fn open_failure_reason_keeps_only_the_reason_of_an_unopenable_index() {
    let guided = |reason: &str| format!("{reason}{OPEN_FAILURE_GUIDANCE}");
    let cases: [(&str, Vec<String>, bool, Option<&str>); 6] = [
        ("server error with the guidance", vec![guided("Error: database is locked")], true, Some("database is locked")),
        ("error with the guidance", vec![guided("database is locked")], true, Some("database is locked")),
        ("error with other text", vec!["Error: query must be a non-empty string".to_string()], true, None),
        ("success ending with the guidance", vec![guided("database is locked")], false, None),
        (
            "guidance only in the second item",
            vec!["database is locked".to_string(), guided("x")],
            true,
            None,
        ),
        (
            "reason over several lines",
            vec![guided("cannot open index\nfile is not a database")],
            true,
            Some("cannot open index\nfile is not a database"),
        ),
    ];
    for (name, texts, is_error, expected) in cases {
        assert_eq!(open_failure_reason(&answer(&texts, is_error)).as_deref(), expected, "{name}");
    }
}
