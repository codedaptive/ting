use std::collections::BTreeMap;

use persistence_kit::{RowStore, StoragePredicate, TypedValue};

use super::LayerSearchTotals;
use crate::{Store, StoreError};

impl Store {
    pub fn write_layer_search_totals(&self, totals: &LayerSearchTotals) -> Result<(), StoreError> {
        self.write_transaction(|rows| Self::write_layer_search_totals_on(rows, totals))
    }

    pub(in crate::database) fn write_layer_search_totals_on(
        rows: &dyn RowStore,
        totals: &LayerSearchTotals,
    ) -> Result<(), StoreError> {
        rows.delete("layer_search_totals", &StoragePredicate::IsTrue)
            .map_err(StoreError::Kit)?;
        for (side, counts) in [("own", totals.own), ("hidden", totals.hidden)] {
            rows.insert(
                "layer_search_totals",
                BTreeMap::from([
                    ("side".into(), TypedValue::Text(side.into())),
                    ("documents".into(), TypedValue::Int(i64::from_ne_bytes(counts.documents.to_ne_bytes()))),
                    ("tokens".into(), TypedValue::Int(i64::from_ne_bytes(counts.tokens.to_ne_bytes()))),
                ]),
            )
            .map_err(StoreError::Kit)?;
        }
        Ok(())
    }
}
