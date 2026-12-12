//! Who prints an answer's completeness line or object.
use super::DoneAnswer;

pub fn completeness_owner(answer: &DoneAnswer, json: bool) -> &'static str {
    match (answer.tool.as_str(), answer.cli, json) {
        ("affected", _, true) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:79",
        ("affected", _, false) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:110",
        ("orphans", _, true) => "tools crates/tool-orphans/src/render/json_report.rs:32",
        ("orphans", _, false) => "tools crates/tool-orphans/src/render/text_report.rs:49",
        (_, true, true) => "server crates/cli-nav/src/nav_commands/graph/state_members.rs:17",
        (_, true, false) => "server crates/cli-nav/src/nav_commands/graph/state_member_lines.rs:38",
        (_, false, true) => "tools crates/tool-support/src/handlers/one_state_json_with_folder.rs:41",
        (_, false, false) => "tools crates/tool-support/src/handlers/one_state_text_with_folder.rs:42",
    }
}
