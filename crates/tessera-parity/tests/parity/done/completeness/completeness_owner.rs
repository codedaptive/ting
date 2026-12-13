//! Who prints an answer's completeness line or object.
use super::DoneAnswer;

/// The zone and the product file:line that writes the answer's completeness, as text or (`json`) as its object, at
/// develop 81ad0a65. Callers and impact: the MCP tools end their answer in one_state_text_with_folder or
/// one_state_json_with_folder; the CLI reads the index itself and ends its own (state_member_lines, state_members).
/// Orphans: the CLI prints the MCP tool's report. Affected: CLI only, print_affected (its quiet form writes the same
/// end on stderr).
pub fn completeness_owner(answer: &DoneAnswer, json: bool) -> &'static str {
    match (answer.tool.as_str(), answer.cli, json) {
        ("affected", _, true) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:79",
        ("affected", _, false) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:110",
        ("orphans", _, true) => "tools crates/tool-orphans/src/render/json_report.rs:32",
        ("orphans", _, false) => "tools crates/tool-orphans/src/render/text_report.rs:49",
        (_, true, true) => "server crates/cli-nav/src/nav_commands/graph/state_members.rs:17",
        (_, true, false) => "server crates/cli-nav/src/nav_commands/graph/state_member_lines.rs:38",
        (_, false, true) => "tools crates/tool-support/src/handlers/one_state_json_with_folder.rs:46",
        (_, false, false) => "tools crates/tool-support/src/handlers/one_state_text_with_folder.rs:54",
    }
}
