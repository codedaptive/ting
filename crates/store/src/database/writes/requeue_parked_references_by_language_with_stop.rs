use std::sync::atomic::AtomicBool;

use super::StopOutcome;
use std::collections::BTreeSet;

use ::shared::Language;

use super::requeue_parked_rows_by_language::requeue_parked_rows_by_language;
use crate::database::base::{Store, StoreError};
use crate::database::layered::ReferenceWrites;

impl Store {
    pub fn requeue_parked_references_by_language_with_stop(
        &self,
        language: Language,
        segments: Option<&[&str]>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_parked_references_by_language_with_stop(layer, language, segments, stop);
        }
        self.write_transaction(|rows| requeue_parked_rows_by_language(rows, language, segments, stop))
    }
}
