//! `fold_stamp`: record the revision a fold landed, after its paths are synced, as its job's finish when it was begun,
//! clearing a copied-in mark when it was not.

use std::collections::BTreeSet;
use std::path::Path;

use crate::fold_plan::FoldPlan;
use crate::fold_start::outside_data_folder;
use crate::overlay_error::OverlayError;
use crate::overlay_build_key::FOLD_IN_KEY;
use index_status::close_index_state;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use index_git::{INDEXED_DIRTY_PATHS_KEY, SCOPE_DIGEST_KEY};
use index_stamps::NOT_INDEXED_REMOVED_KEYS;
use ccvcslib::Vcs;
use store_handle::Store;
use graph_data::StoreBatch;

/// Records the landed revision in one transaction: the dirty set under `plan.head` (the plan's dirty paths, those
/// dirty now outside an index data folder of the index kept in `folder` (`outside_data_folder`, as `fold_start`
/// reads them), and `failed`, sorted without repeats, in the `{"commit", "paths"}` shape `indexed_dirty_paths`
/// reads), `plan.head` as the base's commit, an empty `FOLD_IN_KEY`, and, when the fold reconciled the whole tree
/// (`plan.changes.full_rescan`), the repair of a killed full index's `indexing` state (`close_index_state`; its sync,
/// a step of this job, leaves it here), the scope digest read at the fold's start (`plan.scope_digest`, under
/// `SCOPE_DIGEST_KEY`, server spec rule 11) and the three not-indexed counts of its sync's whole-tree walk
/// (`not_indexed`, server spec rule 46). A begun fold (`plan.begun`: it set the incomplete mark before a row write)
/// writes them as its job's finish (`Store::finish_index_job_removing`), which also removes `NOT_INDEXED_REMOVED_KEYS`,
/// the retired ignored-path count, when it writes the counts; so the stamp and its pairs, the removal, the raised
/// write count and the cleared incomplete mark land together or not at all. A fold that was never begun wrote no row:
/// it writes the same pairs in one write that moves `Store::revision`, sets no mark and leaves the write count (server
/// spec rules 52 and 56): `Store::record_caught_up` when the copied-in mark is set, which clears it and so ends a
/// seed's catch-up (rule 55), else `Store::write_batch_with_metadata` with no rows; neither can remove a key, so the
/// retired count stays until a begun finish removes it. A fold of named paths writes no index state and keeps the
/// stored digest, which its start found unchanged, and the stored counts. `updated_at` stamps the metadata.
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
    } else if store.copied_in().map_err(OverlayError::Store)? {
        // A fold never begun wrote no row, so failing here leaves the base in its last finished state (server spec
        // rule 56) and the next catch-up over the moved base (rule 11) brings the landed paths in. The caller treats
        // the error as a fold not done: `sync_base` returns the store error and `fold_in` records nothing.
        store.record_caught_up(&metadata, updated_at)
    } else {
        store.write_batch_with_metadata(&StoreBatch::default(), &metadata, updated_at).map(|_| ())
    };
    written.map_err(OverlayError::Store)
}
