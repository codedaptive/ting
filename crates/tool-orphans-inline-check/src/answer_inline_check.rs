//! `answer_inline_check`: Xiu's C3 answer, whether a function or method can be inlined (server spec rules 57 and
//! 64).
//!
//! It opens the index and reads files on disk, so it has no unit test: crates/tessera/tests/tools/
//! xiu_inline_check.rs (`zit_xiu_inline_check_rust`, `zit_xiu_inline_check_python`,
//! `zit_xiu_inline_check_stale_call_site` and the rest) proves it.

use super::read_inline_check::read_inline_check;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{
    answer_json_in_one_state, answer_json_in_one_state_caught_up, required_string, OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Answers the `symbol` argument, an id or a name, looked up as `symbol` looks it up (`lookup_target`, rule 57), as
/// JSON. A missing, empty or non-string `symbol` is an error; a `format` other than `json` is guidance read from no
/// state. A name matching several symbols or none answers `lookup_target`'s `candidates` or `not_found` object with
/// the state it was read in and no completeness of its own. One symbol answers `read_inline_check` in one state of the index,
/// caught up once when it used a stale file and `fresh_sync` is lent (rules 54 and 55).
pub fn answer_inline_check(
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
        Ok(target) => answer_json_in_one_state_caught_up(project, fresh_sync, |p| read_inline_check(p, &target)),
        Err(miss) => answer_json_in_one_state(project, |_| OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&miss).unwrap_or_default(),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        }),
    }
}
