use ::server_core::protocol::ToolResult;
use ::store::StateRead;
use serde_json::{json, Value};

use super::one_state_answer::OneStateAnswer;
use super::xiu::RevisionMove;
use crate::completeness::{
    completeness_json, index_state_json, state_completeness, state_completeness_counted, unsettled_json,
    unsettled_json_counted,
};

pub fn one_state_json_with_folder(
    outcome: StateRead<OneStateAnswer>,
    stale: &[String],
    moved: Option<&RevisionMove>,
    pending: Option<usize>,
) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let (body, tail) = if body.is_empty() {
                (serde_json::to_string_pretty(&json!({ "message": tail })).unwrap_or_default(), String::new())
            } else {
                (body, tail)
            };
            let mut keys = Vec::new();
            let judged = match completeness {
                Some(mut judged) => {
                    match pending {
                        Some(n) => judged.add_state_counted(&states, stale, n),
                        None => judged.add_state(&states, stale),
                    }
                    Some(judged)
                }
                None => match pending {
                    Some(n) => state_completeness_counted(&states, n),
                    None => state_completeness(&states),
                },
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
            let body = match pending {
                Some(n) => unsettled_json_counted(&states, n),
                None => unsettled_json(&states),
            };
            ToolResult::text(spliced(&body, &keys))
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
        let pretty = serde_json::to_string_pretty(value).unwrap_or_default().replace('\n', "\n  ");
        out.push_str(&format!("{comma}\n  \"{key}\": {pretty}"));
    }
    format!("{out}\n{}", &body[close..])
}
