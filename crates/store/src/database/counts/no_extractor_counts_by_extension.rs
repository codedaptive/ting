use std::collections::BTreeMap;

use super::file_class_paths::file_class_paths;
use super::no_extractor_predicate::no_extractor_predicate;
use super::tally_path_extensions::tally_path_extensions;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    pub fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::no_extractor_counts_by_extension(layer);
        }
        let paths = file_class_paths(self, no_extractor_predicate(), None)?;
        Ok(tally_path_extensions(paths.iter().map(String::as_str)))
    }
}
