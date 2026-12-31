use std::collections::BTreeSet;

use ::shared::Language;

use crate::database::base::{Store, StoreError};
use crate::layer_file::OverrideCause;

impl Store {
    pub fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
        reach: &BTreeSet<OverrideCause>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
        Ok(self.requeue_parked_references_by_language_with_stop(language, segments, reach, None)?.value)
    }
}
