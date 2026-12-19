use std::collections::BTreeMap;

use super::failed_parse_count_at::FailedParseCountAt;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::fallback_only_predicate::fallback_only_predicate;
use crate::database::counts::file_class_count::file_class_count;
use crate::database::counts::file_class_paths::file_class_paths;
use crate::database::counts::merge_extension_counts::merge_extension_counts;
use crate::database::counts::missing_symbols_count::missing_symbols_count;
use crate::database::counts::no_extractor_predicate::no_extractor_predicate;
use crate::database::counts::tally_path_extensions::tally_path_extensions;
use crate::database::query::text_in_chunks::text_in_chunks;

impl FailedParseCountAt for Store {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.failed_parse_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += missing_symbols_count(self, Some(chunk))?;
        }
        Ok(count)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.no_extractor_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += file_class_count(self, no_extractor_predicate(), Some(chunk))?;
        }
        Ok(count)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.fallback_only_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += file_class_count(self, fallback_only_predicate(), Some(chunk))?;
        }
        Ok(count)
    }

    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.no_extractor_counts_by_extension_at(paths);
        }
        let mut counts = BTreeMap::new();
        for chunk in text_in_chunks("files", "path", paths) {
            let matched = file_class_paths(self, no_extractor_predicate(), Some(chunk))?;
            merge_extension_counts(&mut counts, tally_path_extensions(matched.iter().map(String::as_str)));
        }
        Ok(counts)
    }

    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.fallback_only_counts_by_extension_at(paths);
        }
        let mut counts = BTreeMap::new();
        for chunk in text_in_chunks("files", "path", paths) {
            let matched = file_class_paths(self, fallback_only_predicate(), Some(chunk))?;
            merge_extension_counts(&mut counts, tally_path_extensions(matched.iter().map(String::as_str)));
        }
        Ok(counts)
    }
}
