//! `one_state_json_with_folder`: a tool's JSON answer from its one-state read, ending with the state it was read from
//! and, when the folder's revision has moved, the folder's own revision.

use serde_json::{json, Value};
use server_core::protocol::ToolResult;
use store::StateRead;

use crate::one_state_answer::OneStateAnswer;
use tool_support_completeness::completeness_json;
use tool_support_revision::RevisionMove;
use tool_support_state::{index_state_json, state_completeness, unsettled_json};

/// The JSON answer of a one-state read (SPEC-ting-server rules 45, 53, 54, 55 and 56), the sibling of
/// `one_state_text_with_folder`. A `Failed` answer is returned as it is. An `Answer` with an empty `body` is
/// guidance: its `tail` becomes the object `{"message": tail}`, which then gets the keys every other body gets, with
/// nothing after it. Any other `body` is a pretty-printed JSON object, never cut: before its last `}` it gets
/// `completeness`, `indexState`, then, when `moved` is given, `folderRevision` (`RevisionMove::head`, `null` when the
/// folder has no revision), then `staleFiles` when `stale` names any file; what followed that `}`, then `tail`, are
/// kept after it. An answer with a completeness gets it with `add_state`'s `incomplete-index` and `stale` reasons. An
/// answer with none gets `state_completeness`'s object, the `incomplete-index` reason alone, when a state it was read
/// from is not complete, and no `completeness` when every state is. An `Unsettled` read has no rows: `unsettled_json`
/// of the last states seen (`cut-short`, and `incomplete-index` when one of them is not complete), then, when `moved` is given, `folderRevision` after its `indexState` (with no `moved`,
/// `unsettled_json`'s answer, byte for byte).
pub fn one_state_json_with_folder(
    outcome: StateRead<OneStateAnswer>,
    stale: &[String],
    moved: Option<&RevisionMove>,
) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let (body, tail) = if body.is_empty() {
                // Serializing a `Value` cannot fail: every key is a string.
                (serde_json::to_string_pretty(&json!({ "message": tail })).unwrap_or_default(), String::new())
            } else {
                (body, tail)
            };
            let mut keys = Vec::new();
            let judged = match completeness {
                Some(mut judged) => {
                    judged.add_state(&states, stale);
                    Some(judged)
                }
                None => state_completeness(&states),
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
            ToolResult::text(spliced(&unsettled_json(&states), &keys))
        }
    }
}

/// The `folderRevision` key naming the folder's own revision (`RevisionMove::head`, `null` when it has none); none
/// with no `moved`.
fn folder_revision(moved: Option<&RevisionMove>) -> Option<(&'static str, Value)> {
    moved.map(|moved| ("folderRevision", json!(moved.head)))
}

/// `body` with `keys` added as members of its outermost object, before its last `}`, at two-space indent. The body
/// is spliced as text, never parsed, because it may hold lone-surrogate escapes a JSON parser refuses.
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
