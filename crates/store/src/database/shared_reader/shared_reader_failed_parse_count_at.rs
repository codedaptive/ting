use crate::database::base::store_error::StoreError;
use crate::database::overlay::failed_parse_count_at::FailedParseCountAt;
use std::collections::BTreeMap;
use super::shared_reader::SharedReader;

impl FailedParseCountAt for SharedReader {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        self.pick().failed_parse_count_at(paths)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        self.pick().no_extractor_count_at(paths)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        self.pick().fallback_only_count_at(paths)
    }

    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        self.pick().no_extractor_counts_by_extension_at(paths)
    }

    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        self.pick().fallback_only_counts_by_extension_at(paths)
    }
}
