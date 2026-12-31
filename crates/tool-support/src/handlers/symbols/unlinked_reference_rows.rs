use std::collections::HashSet;

use ::shared::Node;
use ::shared::UnresolvedReference;
use ::store::ReferenceReads;
use ::store::StoreError;

use crate::project::IndexedProject;

pub fn unlinked_reference_rows(
    project: &IndexedProject,
    names: &[&str],
) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let store = project.graph().store();
    let by_tail = ReferenceReads::failed_references_named(store, names)?;
    let by_full_name = store.failed_references_with_full_name(names)?;
    Ok(each_reference_once(by_tail.into_iter().chain(by_full_name)))
}

fn each_reference_once(
    rows: impl Iterator<Item = (UnresolvedReference, Node)>,
) -> Vec<(UnresolvedReference, Node)> {
    let mut seen = HashSet::new();
    rows.filter(|(reference, _)| reference.row_id.is_none_or(|id| seen.insert(id))).collect()
}
