//! `remove_tracked`: the references a file that is gone gives back to the files that pointed into it.

use std::collections::HashSet;

use crate::incoming_edges::incoming_edges;
use crate::reattach_edges::reattach_edges;
use shared_model::UnresolvedReference;
use graph_api::EdgeReads;
use graph_api::NodeReads;
use graph_data::GraphError;

/// The fork's `removeTracked`, its read half: the edges other files have into the file at `path` (except from files
/// in `rewritten`, see `incoming_edges`) go back to the references that made them (their callers live in files this
/// sync does not revisit, so this is their only chance to bind to another definition, or to be parked until the
/// symbol reappears). An edge with no reference stamp is dropped with its target. Reads only: `remove_files`
/// deletes the file's rows and writes these references in one transaction.
pub(super) fn remove_tracked<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    path: &str,
    rewritten: &HashSet<String>,
) -> Result<Vec<UnresolvedReference>, GraphError> {
    let (prior, incoming) = incoming_edges(store, path, rewritten)?;
    let (_, references) = reattach_edges(incoming, &prior, &[]);
    Ok(references)
}
