use super::requeue_parked_rows::requeue_parked_rows;
use crate::database::base::{Store, StoreError};
use crate::database::layered::ReferenceWrites;

impl Store {
    pub fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_parked_references(layer, names);
        }
        self.write_transaction(|rows| requeue_parked_rows(rows, names, |_| Ok(())))
    }
}
