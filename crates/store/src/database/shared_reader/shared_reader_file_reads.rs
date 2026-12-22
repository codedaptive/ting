use ::shared::{FileRecord, Node};
use crate::FileReads;
use crate::database::base::store_error::StoreError;
use crate::database::explore::DominantFileResult;
use std::collections::BTreeMap;
use super::shared_reader::SharedReader;

impl FileReads for SharedReader {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        self.pick().all_files()
    }

    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        self.pick().file_by_path(path)
    }

    fn file_paths(&self) -> Result<Vec<String>, StoreError> {
        self.pick().file_paths()
    }

    fn files_by_paths(&self, paths: &[&str]) -> Result<Vec<FileRecord>, StoreError> {
        self.pick().files_by_paths(paths)
    }

    fn index_health(&self) -> Result<::shared::IndexHealth, StoreError> {
        self.pick().index_health()
    }

    fn declared_test_paths(&self) -> Result<std::collections::HashSet<String>, StoreError> {
        self.pick().declared_test_paths()
    }

    fn test_scope(&self) -> Result<::shared::DeclaredTests, StoreError> {
        self.pick().test_scope()
    }

    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        self.pick().file_hashes()
    }

    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError> {
        self.pick().cobol_files_by_stem(member)
    }

    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        self.pick().dominant_file()
    }

    fn failed_parse_count(&self) -> Result<usize, StoreError> {
        self.pick().failed_parse_count()
    }

    fn no_extractor_count(&self) -> Result<usize, StoreError> {
        self.pick().no_extractor_count()
    }

    fn fallback_only_count(&self) -> Result<usize, StoreError> {
        self.pick().fallback_only_count()
    }

    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        self.pick().no_extractor_counts_by_extension()
    }

    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        self.pick().fallback_only_counts_by_extension()
    }

    fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        self.pick().size_exceeded_paths()
    }
}
