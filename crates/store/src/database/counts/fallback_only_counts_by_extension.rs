use std::collections::BTreeMap;

use super::fallback_only_predicate::fallback_only_predicate;
use super::file_class_paths::file_class_paths;
use super::tally_path_extensions::tally_path_extensions;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    pub fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::fallback_only_counts_by_extension(layer);
        }
        let paths = file_class_paths(self, fallback_only_predicate(), None)?;
        Ok(tally_path_extensions(paths.iter().map(String::as_str)))
    }
}
