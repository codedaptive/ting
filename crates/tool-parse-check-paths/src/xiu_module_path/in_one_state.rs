//! `in_one_state`: a C1 or C2 JSON answer given with the index state it is read in.

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::{answer_json_in_one_state, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};

/// `value` answered with the index state it is given in (`indexState`), and no completeness or used files.
pub(crate) fn in_one_state(project: &IndexedProject, value: Value) -> ToolResult {
    let body = serde_json::to_string_pretty(&value).unwrap_or_default();
    answer_json_in_one_state(project, |_| OneStateAnswer::Answer {
        body: body.clone(),
        tail: String::new(),
        completeness: None,
        used: Vec::new(),
    })
}

/// `unsupported_json` of `language` (server spec rule 57), answered in one state of `project`'s index: that object
/// with its `indexState` and nothing else, no completeness and no used files.
pub fn unsupported(project: &IndexedProject, language: &str) -> ToolResult {
    in_one_state(project, unsupported_json(language))
}

/// `{"unsupported": "not supported for <language> yet"}` for `language`, with no other key: the caller adds the
/// index state it is answered in.
pub(crate) fn unsupported_json(language: &str) -> Value {
    json!({ "unsupported": format!("not supported for {language} yet") })
}
