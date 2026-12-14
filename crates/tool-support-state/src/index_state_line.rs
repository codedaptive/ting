//! `index_state_line`: the index states an answer was read from, as text lines.

use ::graph_api::LayerState;

/// One `Index: <revision> write <count>` line per layer, top layer first, joined with "\n" and with no trailing
/// newline (SPEC-codegraph-server rule 53); `<revision>` is the layer's recorded revision, or `no revision` when none
/// is recorded or it is empty. No states give "".
pub fn index_state_line(states: &[LayerState]) -> String {
    states
        .iter()
        .map(|state| {
            let revision = state.recorded_revision.as_deref().filter(|r| !r.is_empty()).unwrap_or("no revision");
            format!("Index: {revision} write {}", state.writes)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
