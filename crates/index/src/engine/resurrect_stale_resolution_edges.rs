use std::collections::HashSet;
use std::sync::atomic::AtomicBool;

use super::distinct_files::distinct_files;
use super::plan_rebind::plan_rebind;
use ::store::{StopOutcome, Store, StoreError};

const PER_NAME_CEILING: usize = 500;

pub(crate) fn resurrect_stale_resolution_edges(
    store: &Store,
    delta: &[String],
    changed: &HashSet<String>,
    counted_up_to: Option<i64>,
    stop: Option<&AtomicBool>,
) -> Result<StopOutcome<Vec<String>>, StoreError> {
    let names: Vec<&str> = delta.iter().map(String::as_str).collect();
    let candidates = store.resolution_edges_by_target_name(&names, PER_NAME_CEILING, counted_up_to)?;
    let (ids, references) = plan_rebind(candidates, changed);
    if references.is_empty() {
        return Ok(StopOutcome { value: vec![], stopped: false });
    }
    let outcome = store.replace_edges_with_references_with_stop(&ids, &references, stop)?;
    Ok(StopOutcome {
        value: distinct_files(references.into_iter().map(|reference| reference.file_path)),
        stopped: outcome.stopped,
    })
}
