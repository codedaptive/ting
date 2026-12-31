//! `handle_callers_noting`: answer `callers`, noting the files it shows.
//! No sibling test: it reads a real store. The callers tests of crates/ccting/tests/tools (`tool_callers_json.rs`,
//! `tool_nav_handle_callers.rs`) prove the answer through `handle_callers`, and
//! crates/ccting/tests/tools/tool_tokens_saved_baseline.rs and tool_tokens_saved_json.rs prove the files it notes.

use std::cell::RefCell;

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::clamped_number;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::symbols::neighbour_answer_noting;
use ::tool_support::handlers::symbols::NeighbourSide;
use ::tool_support::project::IndexedProject;
use ::tool_support::tokens_saved::answer_noting_in_one_state;

use super::callers_json_answer::callers_json_answer;
use crate::handlers::impact::read_impact_args;

/// The fork's `handleCallers`. A missing or empty `symbol` is refused before any read, with no `Index:` line; then a
/// `format` other than absent, null, `text` or `json` is answered with `read_impact_args`' guidance, as plain text.
/// `json` clamps `limit` to 1..100 (default 20) here, the MCP tool's bound, and passes it to `callers_json_answer`,
/// read in one state of the index (`answer_noting_in_one_state`, judged): the CLI's callers object with its
/// `completeness`, `indexState` and `staleFiles` (SPEC-codegraph-server rules 45, 46 and 53), or the catch-up guidance
/// object with its `not-run` completeness when an index layer is not caught up over its base's new revision (rule 11).
/// Otherwise, as text, the fork's callers listing through `neighbour_answer_noting`.
///
/// `files` is replaced with the files a settled answer shows, in the order it shows them (as text, only those its
/// printed body shows), for the tokens-saved baseline (rule 25). A refused call and the format guidance leave `files`
/// as it is; an unsettled read, a failed one and the catch-up guidance note none.
pub(crate) fn handle_callers_noting(
    project: &IndexedProject,
    args: &Map<String, Value>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    match read_impact_args(args) {
        Err(guidance) => ToolResult::text(guidance),
        Ok(true) => callers_json_noting(project, args, symbol, files),
        Ok(false) => neighbour_answer_noting(project, args, NeighbourSide::Callers, files),
    }
}

/// The JSON answer, crediting the files a settled answer's object shows (`answer_noting_in_one_state`).
fn callers_json_noting(
    project: &IndexedProject,
    args: &Map<String, Value>,
    symbol: &str,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let limit = clamped_number(args, "limit", 20.0, 1.0, 100.0);
    answer_noting_in_one_state(project, true, true, files, |p, noted| {
        callers_json_answer(p, args, symbol, limit, noted)
    })
}
