//! `answer_references`: Xiu's B1 answer, every place a symbol's own name is written (server spec rules 57 and 59).
//!
//! It opens the index and reads files on disk, so it has no unit test: crates/tessera/tests/tools/xiu_references.rs
//! (`zit_xiu_references_rust`, `zit_xiu_references_python`, `zit_xiu_references_stale_file_omits_places`) proves it.

use super::read_references::read_references;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{
    answer_json_in_one_state_caught_up, answer_json_judged_in_one_state, required_string, OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Answers the `symbol` argument, an id or a name, looked up as `symbol` looks it up (`lookup_target`, rule 57), as
/// JSON. A missing, empty or non-string `symbol` is an error; a `format` other than `json` is guidance read from no
/// state. A name matching several symbols or none answers `lookup_target`'s `candidates` or `not_found` object with
/// the state it was read in and no completeness of its own. One symbol answers `read_references` in one state of the index,
/// caught up once when it used a stale file and `fresh_sync` is lent (rules 54 and 55). Either read, when an index
/// layer is not caught up over its base's new revision, answers the catch-up guidance object with its `not-run`
/// completeness instead (rule 11).
pub fn answer_references(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let query = match required_string(args, "symbol") {
        Ok(query) => query,
        Err(error) => return error,
    };
    match args.get("format") {
        None => {}
        Some(Value::String(format)) if format == "json" => {}
        Some(Value::String(format)) => return ToolResult::text(format!("✗ format must be json, got \"{format}\"")),
        Some(_) => return ToolResult::text("✗ format must be json.".to_string()),
    }
    match lookup_target(project, query, fresh_sync) {
        Ok(target) => answer_json_in_one_state_caught_up(project, fresh_sync, |p| read_references(p, &target)),
        Err(miss) => answer_json_judged_in_one_state(project, |_| OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&miss).unwrap_or_default(),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        }),
    }
}
