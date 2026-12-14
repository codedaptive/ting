//! `revision_moved`: whether a folder's checked-out revision has moved since the index recorded one.

use crate::revision_move::RevisionMove;
use ccvcslib::Vcs;
use std::path::Path;
use graph_data::LayerState;

/// The move when the top layer (`states[0]`) records a revision and the folder's `HEAD` at `root` differs from it
/// (server spec rule 55: a branch switch or a checkout). Both are compared as full ids, trimmed. A `HEAD` that cannot
/// be read or is blank is no revision (`head: None`): a move when the layer records a non-empty revision, and not
/// moved when it records an empty one (none beside none). A recorded empty revision (a full write in flight) counts as
/// moved whenever `HEAD` reads a revision. No states, or a layer that never recorded a revision: not moved.
pub fn revision_moved(vcs: &dyn Vcs, root: &Path, states: &[LayerState]) -> Option<RevisionMove> {
    let recorded = states.first()?.recorded_revision.as_deref()?.trim();
    let head = vcs.revision(root).ok().map(|head| head.0.trim().to_owned()).filter(|head| !head.is_empty());
    let moved = match &head {
        Some(head) => head != recorded,
        None => !recorded.is_empty(),
    };
    moved.then(|| RevisionMove { recorded: recorded.to_owned(), head })
}
