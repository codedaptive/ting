//! `answer_orphaned_by`: Xiu's B3 answer, the symbols a set would leave unreached (server spec rules 57 and 61).
//!
//! It opens the index and reads files on disk, so it has no unit test. The integration tests in
//! crates/tessera/tests/tools/xiu_orphaned_by.rs prove it.

use super::orphaned_by_read::orphaned_by_read;
use super::read_orphaned_by_args::read_orphaned_by_args;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{answer_json_in_one_state_caught_up, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Reads the arguments (`read_orphaned_by_args`; a refusal is answered as it is), then looks each symbol up in order
/// (`lookup_target`). The first that matches none or several answers that `not_found` or `candidates` object alone
/// with its index state; nothing else is answered (rule 61). Otherwise the set's answer (`orphaned_by_read`), read in
/// one state of the index and caught up once when it used a stale file and `fresh_sync` is lent, always as JSON.
pub fn answer_orphaned_by(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let queries = match read_orphaned_by_args(args) {
        Ok(queries) => queries,
        Err(refusal) => return refusal,
    };
    let mut set = Vec::new();
    for query in &queries {
        match lookup_target(project, query, fresh_sync) {
            Ok(node) => set.push(node),
            Err(miss) => return answer_json_in_one_state_caught_up(project, fresh_sync, |_| alone(&miss)),
        }
    }
    answer_json_in_one_state_caught_up(project, fresh_sync, |p| orphaned_by_read(p, &set))
}

/// The lookup's miss as the whole body, with no completeness of its own and no files used.
fn alone(miss: &Value) -> OneStateAnswer {
    OneStateAnswer::Answer {
        // Serializing a `Value` cannot fail: every key is a string.
        body: serde_json::to_string_pretty(miss).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used: Vec::new(),
    }
}
