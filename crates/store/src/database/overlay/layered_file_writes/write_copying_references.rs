use std::cell::Cell;
use std::collections::HashSet;

use persistence_kit::{Column, OrderClause, RowStore, TypedValue};

use super::super::appended_copies::appended_copies;
use super::super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

impl LayeredStore {
    pub(in super::super) fn write_copying_references<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<(T, HashSet<ReferenceKey>), StoreError>,
    ) -> Result<T, StoreError> {
        let copied_keys = Cell::new(HashSet::new());
        self.patch_shadow_through(
            |_| {
                let (value, keys) = self.layer_transaction(work)?;
                copied_keys.set(keys);
                Ok(value)
            },
            || {
                let order = [OrderClause::descending(Column::new("unresolved_refs", "id"))];
                let top = self.overlay.rows()
                    .query_projected("unresolved_refs", &["id"], None, &order, Some(1), None)
                    .map_err(StoreError::Kit)?;
                let after = match top.first().and_then(|row| row.values.get("id")) {
                    Some(TypedValue::Int(id)) => *id,
                    _ => 0,
                };
                let keys = &copied_keys;
                Ok(move |owned| appended_copies(&self.overlay, &*self.base, owned, after, keys.take()))
            },
        )
    }
}
