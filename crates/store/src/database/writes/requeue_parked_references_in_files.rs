use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use super::requeue_parked_rows_in_files::requeue_parked_rows_in_files;
use super::StopOutcome;
use crate::database::base::{Store, StoreError};
use crate::layer_file::OverrideCause;

impl Store {
    pub fn requeue_parked_references_in_files(
        &self,
        files: &[String],
        reach: &BTreeSet<OverrideCause>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_requeue_parked_references_in_files(files, reach, stop);
        }
        self.write_transaction(|rows| requeue_parked_rows_in_files(rows, files, stop, |_| Ok(())))
    }
}
