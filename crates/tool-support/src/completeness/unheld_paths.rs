//! `unheld_paths`: how many of the repository's paths an open project's sparse folder does not hold, by class.
//! No sibling test: it needs a real project over a real working copy. The tests
//! `zit_callers_unheld_sparse` and `zit_callers_unheld_full` (crates/tessera/tests/tools/partial_folder.rs) prove it
//! through the callers answer;
//! `rit_unlinked_read_failure_is_a_tool_failure` (handlers/symbols/neighbour_answer_tests.rs) proves it keeps the
//! answer's pending store error.

use ::server_core::projects::ProjectHandle;

use super::NotIndexedCounts;
use crate::folder::{is_partial_index, unheld_path_counts};
use crate::project::IndexedProject;

pub fn unheld_paths(project: &IndexedProject) -> NotIndexedCounts {
    if !is_partial_index(project) {
        return NotIndexedCounts::default();
    }
    unheld_path_counts(project.root())
}
