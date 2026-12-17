//! `write_bundles`: write file bundles to the store in one transaction.

use crate::with_bundle_batch::with_bundle_batch;
use crate::file_bundle::FileBundle;
use graph_data::BatchReport;
use graph_api::FileWrites;
use graph_data::GraphError;

/// Writes every bundle's nodes, edges, references and record through `Store::write_batch`, all in one transaction
/// (the fork's `storeFileBundle`, several files at a time when given several). One bundle is written from its own
/// rows; several are gathered into one batch first (`with_bundle_batch`). Bundles with no record (`Skipped`,
/// `ReadError`) add no file row.
pub fn write_bundles(store: &dyn FileWrites, bundles: &[FileBundle]) -> Result<BatchReport, GraphError> {
    with_bundle_batch(bundles, |batch| store.write_batch(batch))
}
