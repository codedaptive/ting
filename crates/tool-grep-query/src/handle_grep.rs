//! `handle_grep`: answer `grep`.

use super::grep_parts::grep_parts;
use super::pattern_refusal::pattern_refusal;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::{answer_in_one_state, answer_json_in_one_state};
use ::tool_support::project::IndexedProject;
use ::tool_support::text_search::js_pattern_error;
use serde_json::{Map, Value};

/// Port of grep-mcp.ts `handleGrepTool`. A missing `pattern` and a `strict` that is not a boolean are refused before
/// any read, success-shaped, with no index state. So is a pattern that is not `fixed` and that the search's JS check
/// (`js_pattern_error`, with `ignore_case`) refuses: `pattern_refusal`'s sentence. Otherwise the answer is `grep_parts`
/// read in one state of the index (SPEC-codegraph-server rules 53 and 54). As text (`answer_in_one_state`): the hits
/// or the guidance, then a blank line, the completeness line `state_completeness` gives when the index is incomplete,
/// a `Stale: <path>` line for each file with a hit in the answer that differs on disk and the `Index:` lines of the
/// state read; the hits are cut at the fork's cap and that end follows the cut.
/// With `json: true` (`answer_json_in_one_state`): the hits object, never cut, also carries `completeness` (the
/// `incomplete-index` reason alone, only when the index is incomplete), `indexState`, and
/// `staleFiles` when a file with a hit in the answer is stale; guidance with no hits object is the object of
/// `message`, `completeness` when the index is incomplete, `indexState` and `staleFiles` when stale. A refused pattern and a failed search
/// carry no index state.
pub fn handle_grep(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let Some(pattern) = args.get("pattern").and_then(Value::as_str) else {
        return ToolResult::text(
            "grep needs a `pattern` string (a regex, or a literal with fixed: true).",
        );
    };
    if args
        .get("strict")
        .is_some_and(|value| !value.is_null() && !value.is_boolean())
    {
        return ToolResult::text("strict must be true or false.");
    }
    if args.get("fixed").and_then(Value::as_bool) != Some(true) {
        let ignore_case = args.get("ignore_case").and_then(Value::as_bool) == Some(true);
        if let Some(message) = js_pattern_error(pattern, ignore_case) {
            return ToolResult::text(pattern_refusal(pattern, &message));
        }
    }
    if args.get("json").and_then(Value::as_bool) == Some(true) {
        return answer_json_in_one_state(project, |p| grep_parts(p, args, pattern));
    }
    answer_in_one_state(project, |p| grep_parts(p, args, pattern))
}
