use std::collections::BTreeSet;
use std::path::Path;

use super::fold_plan::FoldPlan;
use super::fold_start::outside_data_folder;
use super::overlay_error::OverlayError;
use super::FOLD_IN_KEY;
use crate::engine::close_index_state;
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, NOT_INDEXED_REMOVED_KEYS, SCOPE_DIGEST_KEY};
use ::repo_state::Vcs;
use ::store::{Store, StoreBatch};

pub(super) fn fold_stamp(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    folder: &str,
    plan: &FoldPlan,
    failed: &[String],
    not_indexed: Option<&[(&'static str, String); 3]>,
    updated_at: i64,
) -> Result<(), OverlayError> {
    let now = outside_data_folder(vcs.dirty_paths(root).map_err(OverlayError::Vcs)?, folder);
    let dirty: BTreeSet<&str> = plan.dirty.iter().chain(&now).chain(failed).map(String::as_str).collect();
    let state = serde_json::json!({ "commit": plan.head.0, "paths": dirty }).to_string();
    let mut metadata = vec![
        (INDEXED_DIRTY_PATHS_KEY, state.as_str()),
        (INDEXED_AT_COMMIT_KEY, plan.head.0.as_str()),
        (FOLD_IN_KEY, ""),
    ];
    if plan.changes.full_rescan {
        metadata.extend(close_index_state(store));
        metadata.push((SCOPE_DIGEST_KEY, plan.scope_digest.as_str()));
        metadata.extend(not_indexed.into_iter().flatten().map(|(key, value)| (*key, value.as_str())));
    }
    let removed: &[&str] =
        if plan.changes.full_rescan && not_indexed.is_some() { NOT_INDEXED_REMOVED_KEYS } else { &[] };
    let written = if plan.begun {
        store.finish_index_job_removing(&StoreBatch::default(), &metadata, removed, updated_at).map(|_| ())
    } else {
        store.write_batch_with_metadata(&StoreBatch::default(), &metadata, updated_at).map(|_| ())
    };
    written.map_err(OverlayError::Store)
}
