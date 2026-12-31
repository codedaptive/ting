use super::LayerSearchTotals;
use crate::{Store, StoreError};

impl Store {
    pub fn write_layer_search_totals(&self, totals: &LayerSearchTotals) -> Result<(), StoreError> {
        self.write_transaction(|rows| Self::write_layer_search_totals_on(rows, totals))
    }
}
