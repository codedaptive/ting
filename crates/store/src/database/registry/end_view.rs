use persistence_kit::StoragePredicate;

use super::holder_matches::holder_matches;
use super::id_eq::id_eq;
use super::{LeaseHolder, Registry};
use crate::StoreError;

impl Registry {
    pub fn end_view(&self, holder: &LeaseHolder, view_id: i64) -> Result<usize, StoreError> {
        self.transaction(|rows| {
            let table = "registry_leases";
            let predicate = StoragePredicate::And(vec![id_eq(table, "view_id", view_id), holder_matches(holder)]);
            rows.delete(table, &predicate).map_err(StoreError::Kit)
        })
    }
}
