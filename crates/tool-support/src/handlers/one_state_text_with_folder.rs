use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::xiu::RevisionMove;
use crate::completeness::{
    completeness_line, index_state_line, reason_details, stale_block, state_completeness,
    state_completeness_counted, unsettled_state_completeness, unsettled_state_completeness_counted,
    ReasonKind,
};
use crate::text::truncate_output;

const OUTPUT_CAP: &str = "the 15,000-unit output cap";

pub fn one_state_text_with_folder(
    outcome: StateRead<OneStateAnswer>,
    stale: &[String],
    moved: Option<&RevisionMove>,
    pending: Option<usize>,
) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let kept = truncate_output(&body);
            let cut = kept != body;
            let judged = match completeness {
                Some(mut judged) => {
                    match pending {
                        Some(n) => judged.add_state_counted(&states, stale, n),
                        None => judged.add_state(&states, stale),
                    }
                    if cut {
                        judged.add(reason_details(ReasonKind::CutShort, 0, &[OUTPUT_CAP]));
                    }
                    Some(judged)
                }
                None => match pending {
                    Some(n) => state_completeness_counted(&states, n),
                    None => state_completeness(&states),
                },
            };
            let line = judged.map(|judged| format!("{}\n", completeness_line(&judged))).unwrap_or_default();
            let end =
                format!("{tail}\n\n{line}{}{}{}", stale_block(stale), folder_line(moved), index_state_line(&states));
            ToolResult::text(format!("{kept}{end}"))
        }
        StateRead::Unsettled { states } => ToolResult::text(format!(
            "{}\n{}{}",
            completeness_line(&match pending {
                Some(n) => unsettled_state_completeness_counted(&states, n),
                None => unsettled_state_completeness(&states),
            }),
            folder_line(moved),
            index_state_line(&states)
        )),
    }
}

fn folder_line(moved: Option<&RevisionMove>) -> String {
    moved.map(|moved| format!("Folder: {}\n", moved.head.as_deref().unwrap_or("no revision"))).unwrap_or_default()
}
