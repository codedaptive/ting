//! `unheld_paths`: how many of the repository's paths an open project's sparse folder does not hold, by class.
//! No sibling test: it needs a real project over a real working copy. The tests
//! `zit_callers_unheld_sparse` and `zit_callers_unheld_full` (crates/tessera/tests/tools/partial_folder.rs) prove it
//! through the callers answer;
//! `rit_unlinked_read_failure_is_a_tool_failure` (handlers/symbols/neighbour_answer_tests.rs) proves it keeps the
//! answer's pending store error.

use ::server_core::projects::ProjectHandle;

use tool_support_folder::{is_partial_index, unheld_path_counts, NotIndexedCounts};
use tool_support_project::IndexedProject;

/// The paths of the repository the project's folder does not hold, by class (`unheld_path_counts`), which
/// SPEC-ting-server rule 46 counts. Zero counts for an overlay, whose base answers for those paths (SPEC-ting-server rule 3), and
/// for a folder that is not partial (`is_partial_index`, cached per index state, so a full folder pays no listing).
/// `is_partial_index` leaves the graph's pending store error in place, so the answer still reports an error an
/// earlier read of it recorded.
pub fn unheld_paths(project: &IndexedProject) -> NotIndexedCounts {
    if project.has_base() || !is_partial_index(project) {
        return NotIndexedCounts::default();
    }
    unheld_path_counts(project.root())
}
