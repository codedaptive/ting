use ::server_core::protocol::{AnswerKind, ToolResult};
use ::store::StateRead;
use serde_json::{json, Value};

use super::one_state_answer::OneStateAnswer;
use super::xiu::RevisionMove;
use crate::completeness::{completeness_json, index_state_json, state_completeness_waiting, unsettled_json_waiting};

pub fn one_state_json_with_folder(
    outcome: StateRead<OneStateAnswer>,
    stale: &[String],
    moved: Option<&RevisionMove>,
    waiting: usize,
) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::StaleLayerGuidance { tail, completeness }, states } => {
            let answer = OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() };
            let mut result = one_state_json_with_folder(StateRead::Read { value: answer, states }, stale, moved, waiting);
            result.kind = AnswerKind::StaleLayerGuidance;
            result
        }
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let (body, tail) = if body.is_empty() {
                (serde_json::to_string_pretty(&json!({ "message": tail })).unwrap_or_default(), String::new())
            } else {
                (body, tail)
            };
            let mut keys = Vec::new();
            let judged = match completeness {
                Some(mut judged) => {
                    judged.add_state_waiting(&states, stale, waiting);
                    Some(judged)
                }
                None => state_completeness_waiting(&states, waiting),
            };
            if let Some(judged) = judged {
                keys.push(("completeness", completeness_json(&judged)));
            }
            keys.push(("indexState", index_state_json(&states)));
            keys.extend(folder_revision(moved));
            if !stale.is_empty() {
                keys.push(("staleFiles", json!(stale)));
            }
            ToolResult::text(format!("{}{tail}", spliced(&body, &keys)))
        }
        StateRead::Unsettled { states } => {
            let keys: Vec<_> = folder_revision(moved).into_iter().collect();
            ToolResult::text(spliced(&unsettled_json_waiting(&states, waiting), &keys))
        }
    }
}

fn folder_revision(moved: Option<&RevisionMove>) -> Option<(&'static str, Value)> {
    moved.map(|moved| ("folderRevision", json!(moved.head)))
}

fn spliced(body: &str, keys: &[(&str, Value)]) -> String {
    let close = body.rfind('}').unwrap_or(body.len());
    let members = body[..close].trim_end();
    let mut out = members.to_string();
    for (index, (key, value)) in keys.iter().enumerate() {
        let comma = if index == 0 && members.ends_with('{') { "" } else { "," };
        // Serializing a `Value` cannot fail: every key is a string.
        let pretty = serde_json::to_string_pretty(value).unwrap_or_default().replace('\n', "\n  ");
        out.push_str(&format!("{comma}\n  \"{key}\": {pretty}"));
    }
    format!("{out}\n{}", &body[close..])
}
