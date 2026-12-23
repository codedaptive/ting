use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use persistence_kit::RowStore;

use super::super::layered_store::LayeredStore;
use super::super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in super::super) fn write_patching_shadow<T>(
        &self,
        touched: BTreeSet<String>,
        ids: HashSet<String>,
        work: impl FnOnce(&dyn RowStore, &mut Arc<ShadowedReads>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.patching_shadow(touched, ids, |shadow| self.layer_transaction_written(|rows| work(rows, shadow)))
    }
}
