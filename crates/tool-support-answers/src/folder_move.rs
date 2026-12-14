//! `folder_move`: the move of the folder's revision a source answer names, none while the index is copied in.

use ::tool_protocol::ProjectHandle;
use ::graph_api::LayerState;

use tool_support_revision::{revision_moved, RevisionMove};

/// The move of `project`'s folder revision from the one the top of `states` records (`revision_moved`), or
/// none while the index's copied-in mark is set: a copied-in index names its sibling's state, never the folder's own
/// revision (SPEC-codegraph-server rule 55). `copied_in` is the mark as the read that gave `states` read it. A read
/// with none (an unsettled read, or the guidance for a layer not caught up over its base) passes `None`, and the mark
/// is read now (`Store::copied_in`): set, or a read that fails, gives no move; a layer whose pin no longer matches
/// (`GraphError::StaleLayer`) reads as not marked, since a seed marks only a plain store, never an overlay.
pub fn folder_move(
    project: &dyn ProjectHandle,
    states: &[LayerState],
    copied_in: Option<bool>,
) -> Option<RevisionMove> {
    let marked = copied_in.unwrap_or_else(|| {
        !matches!(project.graph().copied_in(), Ok(false) | Err(graph_api::GraphError::StaleLayer { .. }))
    });
    if marked || !project.sources().exists(project.root()) {
        return None;
    }
    revision_moved(project.vcs().as_ref(), project.root(), states)
}
