//! `replace_bundles`: replace the rows of a batch of re-extracted files in one transaction.

use graph_data::ReplaceReport;
use graph_api::FileWrites;
use graph_data::GraphError;
use index_extract::with_bundle_batch;
use index_extract::FileBundle;

/// Writes `bundles` with `Store::replace_file_rows`: every row each bundle's file had (nodes, their edges both ways,
/// their references, the record) is deleted and the bundles' rows are written, all in one transaction, so a reader
/// sees each file either as it was or as rewritten, never absent. A bundle's path is cleared even when the bundle
/// writes no record (the file became unreadable between the reconcile and the extraction): its old rows go.
pub(super) fn replace_bundles(store: &dyn FileWrites, bundles: &[FileBundle]) -> Result<ReplaceReport, GraphError> {
    let paths: Vec<&str> = bundles.iter().map(|b| b.path.as_str()).collect();
    with_bundle_batch(bundles, |batch| store.replace_file_rows(&paths, batch))
}
