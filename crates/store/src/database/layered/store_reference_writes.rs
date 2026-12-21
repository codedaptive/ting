use std::sync::atomic::AtomicBool;
use std::collections::BTreeSet;

use ::shared::{Language, UnresolvedReference};

use super::reference_writes::ReferenceWrites;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::writes::StopOutcome;

impl ReferenceWrites for Store {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        Store::park_references_by_key(self, keys)
    }

    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        Store::delete_references_by_key(self, keys)
    }

    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError> {
        Store::requeue_parked_references(self, names)
    }

    fn requeue_parked_references_by_language_with_stop(
        &self,
        language: Language,
        segments: Option<&[&str]>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
        Store::requeue_parked_references_by_language_with_stop(self, language, segments, stop)
    }

    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        Store::requeue_retryable_parked_references(self, names, per_name_ceiling, per_module_ceiling)
    }

    fn replace_edges_by_key_with_references_with_stop(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError> {
        Store::replace_edges_by_key_with_references_with_stop(self, edge_keys, references, stop)
    }
}
