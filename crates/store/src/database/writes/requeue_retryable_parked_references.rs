use super::requeue_retryable_parked_rows::requeue_retryable_parked_rows;
use crate::database::base::{Store, StoreError};
use crate::database::layered::ReferenceWrites;

impl Store {
    pub fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_retryable_parked_references(
                layer,
                names,
                per_name_ceiling,
                per_module_ceiling,
            );
        }
        self.write_transaction(|rows| requeue_retryable_parked_rows(rows, names, per_name_ceiling, per_module_ceiling))
    }
}
