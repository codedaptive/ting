//! `handle_impact`: answer `impact`.

use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_json_judged_in_one_state;
use ::tool_support::handlers::answer_judged_in_one_state;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;

use super::impact_json_answer::impact_json_answer;
use super::impact_parts::impact_parts;
use tool_nav_json::read_impact_args;

/// The fork's `handleImpact`. A missing or empty `symbol` is refused before any read, with no `Index:` line; then a
/// `format` other than absent, null, `text` or `json` is answered with `read_impact_args`' guidance, as plain text.
/// `json` is `impact_json_answer` read in one state of the index (`answer_json_judged_in_one_state`;
/// SPEC-codegraph-server rules 45, 49, 53 and 54): the CLI's impact object, then its completeness, `indexState` and
/// `staleFiles`. Otherwise, as text, `impact_parts` reads the answer in one state of the index
/// (`answer_judged_in_one_state`; rules 53 and 54). An index layer not caught up over its base's new revision answers,
/// in either format, the catch-up guidance with its `not-run` completeness (rule 11) in place of entries. The
/// text answer ends with a blank line, its completeness line (`impact_completeness` for a found symbol,
/// `not_found_completeness` for a symbol not found, with `incomplete-index` and `stale` added for the state read and
/// the used files that differ on disk), a `Stale:` line for each of those files, then the `Index:` lines. That end
/// follows the cut, whole: the reports before it are cut at the fork's cap (`truncate_output`). A read that failed
/// for another reason than a stale layer is the call's failure, with no `Index:` line. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_impact(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    match read_impact_args(args) {
        Err(guidance) => ToolResult::text(guidance),
        Ok(true) => answer_json_judged_in_one_state(project, |p| impact_json_answer(p, args, symbol)),
        Ok(false) => answer_judged_in_one_state(project, |p| impact_parts(p, args, symbol)),
    }
}
