use ::store::StateRead;
use ::tool_support::completeness::{
    completeness_json, completeness_line, index_state_json, index_state_line, stale_file_lines,
    state_completeness_waiting, unsettled_json_waiting, unsettled_text_waiting,
};
use serde_json::{json, Map, Value};

pub(super) fn context_answer(
    read: &StateRead<(String, Vec<String>)>,
    json: bool,
    waiting: usize,
) -> Result<String, String> {
    let ((text, stale), states) = match read {
        StateRead::Read { value, states } => (value, states),
        StateRead::Unsettled { states } if json => return Ok(format!("{}\n", unsettled_json_waiting(states, waiting))),
        StateRead::Unsettled { states } => return Ok(format!("{}\n", unsettled_text_waiting(states, waiting))),
    };
    let completeness = state_completeness_waiting(states, waiting);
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
