use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use persistence_kit::{RowStore, StoragePredicate};

use super::projected_parked_matches::projected_parked_matches;
use super::requeue_matched_rows::requeue_matched_rows;
use super::StopOutcome;
use crate::database::base::StoreError;
use crate::database::reads::read_failed_file_chunks::read_failed_file_chunks;

pub(in crate::database) fn requeue_parked_rows_in_files(
    rows: &dyn RowStore,
    files: &[String],
    stop: Option<&AtomicBool>,
    on_match: impl Fn(&StoragePredicate) -> Result<(), StoreError>,
) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
    let matches = read_failed_file_chunks(rows, files, |rows, predicate| {
        projected_parked_matches(rows, predicate, &["id", "file_path"], |_| Ok(true))
    })?;
    requeue_matched_rows(rows, matches, stop, on_match)
}
