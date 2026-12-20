use super::{print_graph_json, state_member_lines, state_members};
use ::store::LayerState;
use ::tool_support::completeness::unsettled_completeness;
use serde_json::Value;
use std::io::Write;

pub(in crate::nav_commands) fn unsettled_answer(
    states: &[LayerState],
    waiting: usize,
    json: bool,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let mut completeness = unsettled_completeness();
    completeness.add_state_waiting(states, &[], waiting);
    let members = Value::Object(state_members(Some(&completeness), states, &[]));
    let written = if json {
        print_graph_json(&members, out)
    } else {
        out.write_all(state_member_lines(&members).as_bytes())
    };
    written.map(|()| 0).map_err(|error| error.to_string())
}
