//! `context_answer`: the context command's stdout, naming the index state it was read from
//! (SPEC-ting-server rules 53, 54 and 56).

use graph_data::StateRead;
use tool_support_completeness::{completeness_json, completeness_line};
use tool_support_state::{index_state_json, index_state_line, stale_file_lines, state_completeness, unsettled_json, unsettled_text};
use serde_json::{json, Map, Value};

/// The answer for `read`, a newline-terminated string. A settled read holds the context text and the stale
/// files it names. The index the state read shows unfinished or unrecorded gives `incomplete-index` alone
/// (`state_completeness`); a finished one gives no completeness, never `Complete.`. In markdown: the text
/// without its trailing newlines, one blank line, that completeness line, a `Stale: <path>` line per stale file
/// and the `Index:` lines; under `json`, the text's object with that `completeness`, `indexState` and, when any
/// file is stale, `staleFiles` appended as its last members, pretty-printed as the text was. A read every try of
/// which saw a write is `unsettled_json` or `unsettled_text`. Errs when the JSON text is not an object.
pub(super) fn context_answer(read: &StateRead<(String, Vec<String>)>, json: bool) -> Result<String, String> {
    let ((text, stale), states) = match read {
        StateRead::Read { value, states } => (value, states),
        StateRead::Unsettled { states } if json => return Ok(format!("{}\n", unsettled_json(states))),
        StateRead::Unsettled { states } => return Ok(format!("{}\n", unsettled_text(states))),
    };
    let completeness = state_completeness(states);
    if !json {
        let line = completeness.map(|c| format!("{}\n", completeness_line(&c))).unwrap_or_default();
        let stale = if stale.is_empty() { String::new() } else { format!("{}\n", stale_file_lines(stale)) };
        return Ok(format!("{}\n\n{line}{stale}{}\n", text.trim_end_matches('\n'), index_state_line(states)));
    }
    let mut object: Map<String, Value> = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if let Some(c) = completeness {
        object.insert("completeness".into(), completeness_json(&c));
    }
    object.insert("indexState".into(), index_state_json(states));
    if !stale.is_empty() {
        object.insert("staleFiles".into(), json!(stale));
    }
    serde_json::to_string_pretty(&object).map(|pretty| format!("{pretty}\n")).map_err(|error| error.to_string())
}
