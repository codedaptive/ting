//! `neighbour_answer_noting`: the answer of `callers` and `callees`, noting the files it shows.
//! No sibling test: `neighbour_answer_tests.rs` proves the answer through `neighbour_answer`, and
//! `tokens_saved_baseline_callers_follow_shown_callers_and_repeat_credits_zero`
//! (crates/tessera/tests/tools/tool_tokens_saved_baseline.rs) proves the files it notes.

use std::cell::RefCell;

use crate::neighbour_parts::neighbour_parts;
use crate::neighbour_side::NeighbourSide;
use serde_json::{Map, Value};
use server_core::protocol::ToolResult;
use tool_support_arguments::required_string;
use tool_support_project::IndexedProject;
use tool_support_savings::answer_noting_in_one_state;

/// The fork's callers/callees answers (src/mcp/tools.ts, 4fdda779). A missing or empty `symbol` is refused before
/// any read, with no `Index:` line. Otherwise `neighbour_parts` reads the answer in one state of the index
/// (`answer_noting_in_one_state`, judged for callers and not for callees; SPEC-codegraph-server rules 53 and 54). A callers answer ends with a blank line and its
/// completeness line (`callers_completeness` for a found symbol, `not_found_completeness` for a symbol not found,
/// with `incomplete-index` and `stale` added for the state read and the used files that differ on disk, and
/// `cut-short` when the cap cut the listing); callees
/// have no completeness line of their own (one is added only from an incomplete index, `state_completeness`) and end
/// with a blank line. Then come a `Stale:` line for each used file that differs on
/// disk, and last the `Index:` lines. The notes and that end follow the cut, whole: the listing before them is cut
/// at the fork's cap (`truncate_output`). Over an overlay layer not caught up over its base's new revision, both
/// answer the catch-up guidance (`stale_layer_answer`), callers with its `not-run` completeness line (rule 11). A
/// read that failed for another reason is the call's failure, with no `Index:` line.
///
/// `files` is replaced with the files a settled answer prints, in the order it shows them, for the tokens-saved
/// baseline (rule 25): `neighbour_parts`' shown files, kept by `answer_noting_in_one_state` to those whose path the
/// body shows after the cap, so a row the cap cut is not credited. A refused call leaves `files` as it is; an
/// unsettled read, a failed one and the catch-up guidance note none.
pub fn neighbour_answer_noting(
    project: &IndexedProject,
    args: &Map<String, Value>,
    side: NeighbourSide,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    answer_noting_in_one_state(project, side == NeighbourSide::Callers, false, files, |p, noted| {
        neighbour_parts(p, args, side, symbol, noted)
    })
}
