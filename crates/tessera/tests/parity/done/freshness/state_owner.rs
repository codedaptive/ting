//! Where the product prints, or leaves out, an answer's state lines (SPEC-ting-server rule 53), read from the
//! develop source the check runs against. A table with no logic of its own has no sibling test.

/// The owning zone and file:line that print the state of the answer `answer` (`<tool>/<id>`) in its form (`json`).
/// The route is tool/tessera_args.mjs's: checkpoint, the CLI-only tools, the `-j` rows of search, callers, impact,
/// files and status, and done-15's own CLI extras (`callees/json-*`, `grep/cli-*`) are the CLI's; every other row is
/// the MCP tool's, whose text ends through `one_state_text_with_folder` and whose JSON through
/// `one_state_json_with_folder`.
pub fn state_owner(answer: &str, json: bool) -> &'static str {
    let (tool, id) = answer.split_once('/').unwrap_or((answer, ""));
    match (tool, json) {
        ("checkpoint", false) => "server crates/cli-nav/src/checkpoint_command/print_checkpoint.rs:44",
        ("checkpoint", true) => "server crates/cli-nav/src/checkpoint_command/format_checkpoint_json.rs:46",
        ("status", false) => "tools crates/tool-status/src/handlers/status/render_status.rs:28",
        ("status", true) => "server crates/cli-index/src/status_command/render_status_json.rs:64",
        ("search", true) => "server crates/cli-nav/src/nav_commands/query/print_query_json.rs:24",
        ("files", true) => "server crates/cli-nav/src/nav_commands/listing/print_files_json.rs:61",
        ("callers" | "callees" | "impact", true) => "server crates/cli-nav/src/nav_commands/graph/state_members.rs:19",
        ("context", false) => "server crates/cli-nav/src/explore_commands/context/context_answer.rs:28",
        ("context", true) => "server crates/cli-nav/src/explore_commands/context/context_answer.rs:34",
        ("cycles", false) => "server crates/cli-nav/src/nav_commands/cycles/print_cycles_text.rs:28",
        ("cycles", true) => "server crates/cli-nav/src/nav_commands/cycles/print_cycles_json.rs:38",
        ("affected", false) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:114",
        ("affected", true) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:80",
        ("implementations", false) => "server crates/cli-nav/src/nav_commands/implementations/answer_implementations.rs:121",
        ("implementations", true) => "server crates/cli-nav/src/nav_commands/implementations/answer_implementations.rs:114",
        ("cli-explore", _) => "server crates/cli-nav/src/explore_commands/explore/explore_command.rs:39",
        ("grep", false) if id.starts_with("cli-") => "server crates/cli-host/src/tool_forms/grep/write_grep_answer.rs:126",
        (_, false) => "tools crates/tool-support/src/handlers/one_state_text_with_folder.rs:44",
        (_, true) => "tools crates/tool-support/src/handlers/one_state_json_with_folder.rs:43",
    }
}
