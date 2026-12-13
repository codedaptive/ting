//! `one_state_text_with_folder`: a tool's text answer from its one-state read, ending with the state it was read from
//! and, when the folder's revision has moved, the folder's own revision.

use server_core::protocol::ToolResult;
use store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use tool_support_completeness::{completeness_line, reason_details, ReasonKind};
use tool_support_revision::RevisionMove;
use tool_support_state::{index_state_line, stale_block, state_completeness, unsettled_state_completeness};
use tool_support_text::truncate_output;

/// What cut the body short, as the `cut-short` reason names it: `truncate_output`'s cap.
const OUTPUT_CAP: &str = "the 15,000-unit output cap";

/// The text answer of a one-state read (SPEC-ting-server rules 45, 53, 54, 55 and 56). A `Failed` answer is
/// returned as it is. An `Answer` ends with its `tail`, then, after a blank line, one line each: its completeness
/// line, when it has one; a `Stale:` line for each of the used files that differ on disk and, when the folder's
/// revision moved, each file that differs since the recorded revision (`stale_block`), with or without a completeness
/// line; when `moved` is given, one `Folder: <revision>` line naming the folder's own revision
/// (`RevisionMove::head`, or `no revision` when it has none, as the `Index:` lines write a missing one), once however
/// many states; and last the `Index:` lines of the states it was read from. An answer with a completeness gets
/// `add_state`'s `incomplete-index` and `stale` reasons, `stale` naming those files. An answer with none gets
/// `state_completeness`'s line, the `incomplete-index` reason alone, when a state it was read from is not complete,
/// and no line (never `Complete.`) when every state is. The body is cut at the fork's cap (`truncate_output`) and
/// the end follows the cut, changing no entry of the fork's answer; when the cap cut the body, an answer's own
/// completeness also gets the `cut-short` reason "cut short by the 15,000-unit output cap" (rule 46), added after
/// `add_state`'s and printed where `completeness_line` sorts it (rule 46's order). Guidance in place of entries (an
/// `Answer` with an empty `body`, as `stale_layer_answer` gives) ends the same way, its `Folder:` line included. An
/// `Unsettled` read has no rows: `unsettled_state_completeness`'s line (`cut-short`, and `incomplete-index` when a
/// last state seen is not complete), then, when `moved` is given, the `Folder:` line, then the `Index:` lines of the
/// last states seen (with no `moved`, `unsettled_text`'s answer, byte for byte).
pub fn one_state_text_with_folder(
    outcome: StateRead<OneStateAnswer>,
    stale: &[String],
    moved: Option<&RevisionMove>,
) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let kept = truncate_output(&body);
            let cut = kept != body;
            let judged = match completeness {
                Some(mut judged) => {
                    judged.add_state(&states, stale);
                    if cut {
                        judged.add(reason_details(ReasonKind::CutShort, 0, &[OUTPUT_CAP]));
                    }
                    Some(judged)
                }
                None => state_completeness(&states),
            };
            let line = judged.map(|judged| format!("{}\n", completeness_line(&judged))).unwrap_or_default();
            let end = format!(
                "{tail}\n\n{line}{}{}{}",
                stale_block(stale),
                folder_line(moved),
                index_state_line(&states)
            );
            ToolResult::text(format!("{kept}{end}"))
        }
        StateRead::Unsettled { states } => ToolResult::text(format!(
            "{}\n{}{}",
            completeness_line(&unsettled_state_completeness(&states)),
            folder_line(moved),
            index_state_line(&states)
        )),
    }
}

/// `Folder: <revision>` and a newline naming the folder's own revision (`RevisionMove::head`, or `no revision` when it
/// has none, as the `Index:` lines write a missing one); "" with no `moved`.
fn folder_line(moved: Option<&RevisionMove>) -> String {
    moved.map(|moved| format!("Folder: {}\n", moved.head.as_deref().unwrap_or("no revision"))).unwrap_or_default()
}
