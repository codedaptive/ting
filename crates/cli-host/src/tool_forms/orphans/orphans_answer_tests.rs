// codechi:test rit
use super::orphans_answer::orphans_answer;
use server_core::protocol::ToolResult;
use tool_support::handlers::{error_result, tool_failure};

#[test]
fn zut_orphans_answer_turns_only_a_store_failure_into_a_cross_line() {
    let text = "first line\n✗ second line\n\0";
    let rows = [
        (tool_failure("no index at /x"), ToolResult::text("✗ no index at /x")),
        (ToolResult::text(text), ToolResult::text(text)),
        (error_result("base must be a string"), error_result("base must be a string")),
    ];
    for (given, expected) in rows {
        assert_eq!(orphans_answer(given.clone()), expected, "{given:?}");
    }
}
