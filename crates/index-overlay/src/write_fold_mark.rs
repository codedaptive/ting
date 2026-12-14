//! `write_fold_mark`: record the fold under way (its old commit and paths) under `FOLD_IN_KEY`.

use crate::overlay_build_key::FOLD_IN_KEY;
use store_handle::Store;
use graph_data::StoreBatch;
use store_kit::StoreError;

/// Writes the fold mark, the `{"from", "paths"}` object `read_mark` reads back, under `FOLD_IN_KEY` in one metadata
/// write with no rows, stamped `updated_at`. A fold that stops before its stamp is folded again from this mark.
pub(super) fn write_fold_mark(store: &Store, from: &str, paths: &[String], updated_at: i64) -> Result<(), StoreError> {
    let mark = serde_json::json!({ "from": from, "paths": paths }).to_string();
    store.write_batch_with_metadata(&StoreBatch::default(), &[(FOLD_IN_KEY, mark.as_str())], updated_at)?;
    Ok(())
}
