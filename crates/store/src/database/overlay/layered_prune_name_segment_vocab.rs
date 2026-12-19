use std::collections::HashSet;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::segment_vocab::delete_uncarried_vocab_names::delete_uncarried_vocab_names;

impl LayeredStore {
    pub(in crate::database) fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        self.overlay.require_writer()?;
        let mut carried: HashSet<String> = HashSet::new();
        self.merged_segmentable_name_pages(|names| {
            carried.extend(names.into_iter().map(str::to_string));
            Ok(())
        })?;
        let carried: HashSet<&str> = carried.iter().map(String::as_str).collect();
        self.layer_transaction(|rows| delete_uncarried_vocab_names(rows, &carried))
    }
}
