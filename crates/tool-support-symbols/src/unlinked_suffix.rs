//! `unlinked_suffix`: the unlinked-callers note a callers answer appends when it printed no callers for a definition.
//! No sibling test: it reads a real store. `neighbour_answer_tests.rs` proves it through `neighbour_answer`.

use tool_protocol::ProjectHandle;
use crate::neighbour_side::NeighbourSide;
use shared_model::Node;
use tool_support_lookup::{failed_references, unlinked_names_note};

/// The unlinked-callers note for the distinct names of `nodes` (`unlinked_names_note`), after a blank line, when the
/// answer printed no callers for a definition (`bare`); empty for callees, when not `bare`, or when no failed
/// reference carries those names. A failed read goes to the graph's error slot, which the answer reports as its
/// failure.
pub(crate) fn unlinked_suffix(
    project: &dyn ProjectHandle,
    side: NeighbourSide,
    bare: bool,
    nodes: &[Node],
) -> String {
    if side == NeighbourSide::Callees || !bare {
        return String::new();
    }
    let note = unlinked_names_note(failed_references(project.graph()), nodes).unwrap_or_else(|error| {
        project.record_error(error);
        String::new()
    });
    if note.is_empty() {
        note
    } else {
        format!("\n\n{note}")
    }
}
