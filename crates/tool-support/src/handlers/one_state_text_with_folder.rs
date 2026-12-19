use ::server_core::protocol::{AnswerKind, ToolResult};
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::xiu::RevisionMove;
use crate::completeness::{
    completeness_line, index_state_line, reason_details, stale_block, state_completeness_waiting,
    unsettled_state_completeness, ReasonKind,
};
use crate::text::truncate_output;

const OUTPUT_CAP: &str = "the 15,000-unit output cap";

pub fn one_state_text_with_folder(
    outcome: StateRead<OneStateAnswer>,
    stale: &[String],
    moved: Option<&RevisionMove>,
    waiting: usize,
) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::StaleLayerGuidance { tail, completeness }, states } => {
            let answer = OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() };
            let mut result = one_state_text_with_folder(StateRead::Read { value: answer, states }, stale, moved, waiting);
            result.kind = AnswerKind::StaleLayerGuidance;
            result
        }
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let kept = truncate_output(&body);
            let cut = kept != body;
            let judged = match completeness {
                Some(mut judged) => {
                    judged.add_state_waiting(&states, stale, waiting);
                    if cut {
                        judged.add(reason_details(ReasonKind::CutShort, 0, &[OUTPUT_CAP]));
                    }
                    Some(judged)
                }
                None => state_completeness_waiting(&states, waiting),
            };
            let line = judged.map(|judged| format!("{}\n", completeness_line(&judged))).unwrap_or_default();
            let end =
                format!("{tail}\n\n{line}{}{}{}", stale_block(stale), folder_line(moved), index_state_line(&states));
            ToolResult::text(format!("{kept}{end}"))
        }
        StateRead::Unsettled { states } => ToolResult::text(format!(
            "{}\n{}{}",
            completeness_line(&unsettled_state_completeness(&states, waiting)),
            folder_line(moved),
            index_state_line(&states)
        )),
    }
}

fn folder_line(moved: Option<&RevisionMove>) -> String {
    moved.map(|moved| format!("Folder: {}\n", moved.head.as_deref().unwrap_or("no revision"))).unwrap_or_default()
}
