use std::collections::BTreeMap;

use ::shared::{FileRecord, Node};

use super::file_reads::FileReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::explore::DominantFileResult;

impl FileReads for Store {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        Store::all_files(self)
    }

    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        Store::file_by_path(self, path)
    }

    fn file_paths(&self) -> Result<Vec<String>, StoreError> {
        Store::file_paths(self)
    }

    fn files_by_paths(&self, paths: &[&str]) -> Result<Vec<FileRecord>, StoreError> {
        Store::files_by_paths(self, paths)
    }

    fn index_health(&self) -> Result<::shared::IndexHealth, StoreError> {
        Store::index_health(self)
    }

    fn declared_test_paths(&self) -> Result<std::collections::HashSet<String>, StoreError> {
        Store::declared_test_paths(self)
    }

    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        Store::file_hashes(self)
    }

    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError> {
        Store::cobol_files_by_stem(self, member)
    }

    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        Store::dominant_file(self)
    }

    fn failed_parse_count(&self) -> Result<usize, StoreError> {
        Store::failed_parse_count(self)
    }

    fn no_extractor_count(&self) -> Result<usize, StoreError> {
        Store::no_extractor_count(self)
    }

    fn fallback_only_count(&self) -> Result<usize, StoreError> {
        Store::fallback_only_count(self)
    }

    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        Store::no_extractor_counts_by_extension(self)
    }

    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        Store::fallback_only_counts_by_extension(self)
    }

    fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        Store::size_exceeded_paths(self)
    }
}
