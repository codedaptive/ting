//! `unlinked_reference_sites`: where the index holds failed references with given names, for the callers'
//! unlinked-references note.

use graph_api::FailedReferenceReads;
use std::collections::HashSet;

use shared_model::{Node, UnresolvedReference};
use graph_data::GraphError;

use crate::failed_reference_sites::failed_reference_sites;

/// Retrieve parked rows by both the tail and the full name. An error in either query fails the read.
pub fn failed_references(graph: &dyn FailedReferenceReads)
    -> impl FnOnce(&[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError> + '_
{
    move |names| {
        let mut rows = graph.failed_references_named(names)?;
        rows.extend(graph.failed_references_with_full_name(names)?);
        Ok(rows)
    }
}

/// The sites (`failed_reference_sites`) of every failed reference whose from-node is stored and whose name tail or
/// whose full name is one of `names`, each reference once, for `unlinked_callers_note`. `unlinked_names_note` reads
/// it. No names reads nothing. A store read error is returned for the caller to report.
pub fn unlinked_reference_sites(
    read: impl FnOnce(&[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError>,
    names: &[&str],
) -> Result<Vec<(String, u32)>, GraphError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    Ok(failed_reference_sites(each_reference_once(read(names)?.into_iter())))
}

/// The rows in order, less each row whose `row_id` an earlier row already had. Both store reads set `row_id`; a row
/// without one is kept, since nothing says it repeats another.
fn each_reference_once(
    rows: impl Iterator<Item = (UnresolvedReference, Node)>,
) -> Vec<(UnresolvedReference, Node)> {
    let mut seen = HashSet::new();
    rows.filter(|(reference, _)| reference.row_id.is_none_or(|id| seen.insert(id))).collect()
}
