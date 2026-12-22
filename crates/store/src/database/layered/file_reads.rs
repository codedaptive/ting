use std::collections::BTreeMap;

use ::shared::{FileRecord, Node};

use crate::database::base::store_error::StoreError;
use crate::database::counts::is_fallback_only::is_fallback_only;
use crate::database::counts::is_no_extractor::is_no_extractor;
use crate::database::counts::is_size_exceeded::is_size_exceeded;
use crate::database::counts::tally_by_extension::tally_by_extension;
use crate::database::explore::DominantFileResult;

pub trait FileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError>;
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError>;
    fn file_paths(&self) -> Result<Vec<String>, StoreError> {
        let mut paths: Vec<_> = self.all_files()?.into_iter().map(|file| file.path).collect();
        paths.sort_unstable();
        Ok(paths)
    }

    fn files_by_paths(&self, paths: &[&str]) -> Result<Vec<FileRecord>, StoreError> {
        let mut paths = paths.to_vec();
        paths.sort_unstable();
        paths.dedup();
        paths.into_iter().filter_map(|path| self.file_by_path(path).transpose()).collect()
    }

    fn index_health(&self) -> Result<::shared::IndexHealth, StoreError> {
        crate::database::reads::health_from_files::health_from_files(self.all_files()?.into_iter().map(Ok))
    }

    fn declared_test_paths(&self) -> Result<std::collections::HashSet<String>, StoreError> {
        Ok(self.all_files()?.into_iter().filter(|f| f.test_level.is_some()).map(|f| f.path).collect())
    }

    fn test_scope(&self) -> Result<::shared::DeclaredTests, StoreError> {
        self.declared_test_paths().map(::shared::DeclaredTests::enter)
    }

    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError>;
    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError>;
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError>;

    fn failed_parse_count(&self) -> Result<usize, StoreError> {
        Ok(self.all_files()?.iter().filter(|file| ::shared::missing_symbols(file).is_some()).count())
    }

    fn no_extractor_count(&self) -> Result<usize, StoreError> {
        Ok(self.all_files()?.iter().filter(|file| is_no_extractor(file)).count())
    }

    fn fallback_only_count(&self) -> Result<usize, StoreError> {
        Ok(self.all_files()?.iter().filter(|file| is_fallback_only(file)).count())
    }

    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        Ok(tally_by_extension(self.all_files()?.iter().filter(|file| is_no_extractor(file))))
    }

    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        Ok(tally_by_extension(self.all_files()?.iter().filter(|file| is_fallback_only(file))))
    }

    fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        let mut paths: Vec<String> =
            self.all_files()?.into_iter().filter(is_size_exceeded).map(|file| file.path).collect();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
