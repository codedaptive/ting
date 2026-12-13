//! A navigation command's answer to a one-state read that never settled (SPEC-ting-server
//! rule 54).

use super::print_graph_json::print_graph_json;
use super::state_member_lines::state_member_lines;
use super::state_members::state_members;
use ::store::LayerState;
use ::tool_support::completeness::unsettled_completeness;
use serde_json::Value;
use std::io::Write;

/// The answer with no rows: the `cut-short` completeness (`unsettled_completeness`), with the
/// `incomplete-index` reason added from the last `states` seen when a layer is not complete
/// (`Completeness::add_state`), and those states, as their end lines (`state_member_lines`) or,
/// under `json`, as an object of `completeness` and `indexState`; status 0. A failed write is the
/// command's failure.
pub fn unsettled_answer(
    states: &[LayerState],
    json: bool,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let mut completeness = unsettled_completeness();
    completeness.add_state(states, &[]);
    let members = Value::Object(state_members(Some(&completeness), states, &[]));
    let written = if json {
        print_graph_json(&members, out)
    } else {
        out.write_all(state_member_lines(&members).as_bytes())
    };
    written.map(|()| 0).map_err(|error| error.to_string())
}
