use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use super::add_reach_copy_causes::add_reach_copy_causes;
use super::layered_store::LayeredStore;
use super::visible_parked_references::visible_parked_references;
use crate::database::base::StoreError;
use crate::database::writes::requeue_parked_rows_in_files::requeue_parked_rows_in_files;
use crate::database::writes::StopOutcome;
use crate::layer_file::OverrideCause;

impl LayeredStore {
    pub(in crate::database) fn layered_requeue_parked_references_in_files(
        &self,
        files: &[String],
        reach: &BTreeSet<OverrideCause>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
        if !reach.is_empty()
            && self.copy_listed_parked_base_references(
                |shadow| visible_parked_references(shadow, || self.base.failed_references_in_files_unpaired(files)),
                |_| reach.clone(),
                stop,
            )?
        {
            return Ok(StopOutcome { value: (0, BTreeSet::new()), stopped: true });
        }
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            requeue_parked_rows_in_files(rows, files, stop, |predicate| {
                add_reach_copy_causes(rows, shadow, predicate, reach)
            })
        })
    }
}
