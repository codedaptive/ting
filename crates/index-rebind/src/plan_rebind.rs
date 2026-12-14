//! `plan_rebind`: which resolution edges a sync's rebind turns back into references.

use std::collections::HashSet;

use ::resolve_base_resurrect::resurrect_ref_from_dropped_edge;
use shared_model::UnresolvedReference;
use store_types::ResolutionEdge;

/// The row ids to delete and the references to store pending in their place, in `candidates`' order (fork
/// `4fdda779`, `src/extraction/index.ts`:3629-3643). An edge whose source file is in `changed` is skipped: the sync
/// re-extracted that file and resolved its references moments ago. An edge without a `refName` stamp is skipped
/// too (`resurrect_ref_from_dropped_edge` gives `None`): a wrong deletion is a permanent edge loss, so nothing is
/// deleted that cannot be restored.
pub(super) fn plan_rebind(
    candidates: Vec<ResolutionEdge>,
    changed: &HashSet<String>,
) -> (Vec<i64>, Vec<UnresolvedReference>) {
    candidates
        .into_iter()
        .filter(|found| !changed.contains(&found.source_file_path))
        .filter_map(|found| {
            resurrect_ref_from_dropped_edge(&found.edge, &found.source_file_path, found.source_language)
                .map(|reference| (found.edge_id, reference))
        })
        .unzip()
}
