//! `unlinked_suffix`: the unlinked-callers note a callers answer appends when it printed no callers for a definition.
//! No sibling test: it reads a real store. `neighbour_answer_tests.rs` proves it through `neighbour_answer`.

use crate::neighbour_side::NeighbourSide;
use shared::Node;
use tool_support_lookup::unlinked_names_note;
use tool_support_project::IndexedProject;

/// The unlinked-callers note for the distinct names of `nodes` (`unlinked_names_note`), after a blank line, when the
/// answer printed no callers for a definition (`bare`); empty for callees, when not `bare`, or when no failed
/// reference carries those names. A failed read goes to the graph's error slot, which the answer reports as its
/// failure.
pub(crate) fn unlinked_suffix(
    project: &IndexedProject,
    side: NeighbourSide,
    bare: bool,
    nodes: &[Node],
) -> String {
    if side == NeighbourSide::Callees || !bare {
        return String::new();
    }
    let note = unlinked_names_note(project, nodes).unwrap_or_else(|error| {
        project.graph().record_error(error);
        String::new()
    });
    if note.is_empty() {
        note
    } else {
        format!("\n\n{note}")
    }
}
