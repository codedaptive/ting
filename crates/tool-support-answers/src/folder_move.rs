//! `folder_move`: the move of the folder's revision a source answer names, none while the index is copied in.
//! No sibling test: it reads a real store's mark and runs the real `Vcs`. The integration tests
//! `crates/tessera/tests/tools/tool_source_branch_switch.rs` and `tool_explore_branch_switch.rs` prove the moved case,
//! and `tool_explore_copied_in.rs` proves the copied-in case through explore's settled read.

use ::server_core::projects::ProjectHandle;
use ::store::{LayerState, StoreError};

use tool_support_project::IndexedProject;
use tool_support_revision::{folder_revision_moved, RevisionMove};

/// The move of `project`'s folder revision from the one the top of `states` records (`folder_revision_moved`), or
/// none while the index's copied-in mark is set: a copied-in index names its sibling's state, never the folder's own
/// revision (SPEC-codegraph-server rule 55). `copied_in` is the mark as the read that gave `states` read it. A read
/// with none (an unsettled read, or the guidance for a layer not caught up over its base) passes `None`, and the mark
/// is read now (`Store::copied_in`): set, or a read that fails, gives no move; a layer whose pin no longer matches
/// (`StoreError::StaleLayer`) reads as not marked, since a seed marks only a plain store, never an overlay.
pub fn folder_move(
    project: &IndexedProject,
    states: &[LayerState],
    copied_in: Option<bool>,
) -> Option<RevisionMove> {
    let marked = copied_in.unwrap_or_else(|| {
        !matches!(project.graph().store().copied_in(), Ok(false) | Err(StoreError::StaleLayer { .. }))
    });
    if marked {
        return None;
    }
    folder_revision_moved(project.root(), states)
}
