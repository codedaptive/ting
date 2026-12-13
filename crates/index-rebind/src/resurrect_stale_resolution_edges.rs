//! `resurrect_stale_resolution_edges`: reopen the resolution edges whose answer a sync may have changed.

use std::collections::HashSet;

use crate::distinct_files::distinct_files;
use crate::plan_rebind::plan_rebind;
use ::store::Store;
use ::store::StoreError;

/// Edges per target name past which the name is left out of the rebind whole: the fork's default ceiling for
/// `getResolutionEdgesByTargetName` (fork `4fdda779`, `src/db/queries.ts`:5345). Reopening every edge into a very
/// common name would re-resolve a large share of the graph on each sync that touches one of its definitions; the
/// fork accepts the residual drift of those names instead.
const PER_NAME_CEILING: usize = 500;

/// The fork's `resurrectStaleResolutionEdges` (fork `4fdda779`, `src/extraction/index.ts`:3596-3651): a reference
/// binds to one of the same-named definitions project-wide, so a sync that adds or removes a definition of a `delta`
/// name can change what other files' references to it should bind to. Reads the edges into nodes of those names
/// (`resolution_edges_by_target_name`, counting toward the ceiling only edges up to `counted_up_to` when given),
/// keeps those `plan_rebind` keeps, and replaces them with their references, pending, in one transaction, for the
/// next resolution to bind against the graph as it is now. Deleting first matters: a rebind to the same target
/// writes the same edge again, but one elsewhere would otherwise leave both. Returns the distinct source files of
/// the references written, in first-seen order: the files whose resolution this reopened.
pub(super) fn resurrect_stale_resolution_edges(
    store: &Store,
    delta: &[String],
    changed: &HashSet<String>,
    counted_up_to: Option<i64>,
) -> Result<Vec<String>, StoreError> {
    let names: Vec<&str> = delta.iter().map(String::as_str).collect();
    let candidates = store.resolution_edges_by_target_name(&names, PER_NAME_CEILING, counted_up_to)?;
    let (ids, references) = plan_rebind(candidates, changed);
    if references.is_empty() {
        return Ok(Vec::new());
    }
    store.replace_edges_with_references(&ids, &references)?;
    Ok(distinct_files(references.into_iter().map(|reference| reference.file_path)))
}
