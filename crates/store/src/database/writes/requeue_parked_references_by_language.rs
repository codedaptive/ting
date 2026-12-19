use std::collections::BTreeSet;

use ::shared::Language;

use super::requeue_parked_rows_by_language::requeue_parked_rows_by_language;
use crate::database::base::{Store, StoreError};
use crate::database::layered::ReferenceWrites;

impl Store {
    pub fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_parked_references_by_language(layer, language, segments);
        }
        self.write_transaction(|rows| requeue_parked_rows_by_language(rows, language, segments))
    }
}
