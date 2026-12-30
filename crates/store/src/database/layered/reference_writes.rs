use std::sync::atomic::AtomicBool;
use std::collections::BTreeSet;

use ::shared::{Language, UnresolvedReference};

use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses, ReferenceKey};
use crate::database::writes::StopOutcome;
use crate::layer_file::OverrideCause;

pub trait ReferenceWrites {
    fn park_references_by_key(
        &self,
        keys: &[ReferenceKey],
        causes: &HideCauses<ReferenceKey>,
    ) -> Result<usize, StoreError>;
    fn delete_references_by_key(
        &self,
        keys: &[ReferenceKey],
        causes: &HideCauses<ReferenceKey>,
    ) -> Result<usize, StoreError>;
    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError>;
    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
        reach: &BTreeSet<OverrideCause>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
        Ok(self.requeue_parked_references_by_language_with_stop(language, segments, reach, None)?.value)
    }
    fn requeue_parked_references_by_language_with_stop(
        &self,
        language: Language,
        segments: Option<&[&str]>,
        reach: &BTreeSet<OverrideCause>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError>;
    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError>;
    fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        causes: &HideCauses<EdgeKey>,
    ) -> Result<usize, StoreError> {
        Ok(self.replace_edges_by_key_with_references_with_stop(edge_keys, references, causes, None)?.value)
    }
    fn replace_edges_by_key_with_references_with_stop(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        causes: &HideCauses<EdgeKey>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError>;
}
