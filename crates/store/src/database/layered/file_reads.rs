//! `FileReads`: file records and file-level lookups.

use std::collections::BTreeMap;

use ::shared::{FileRecord, Node};

use crate::database::base::store_error::StoreError;
use crate::database::counts::is_fallback_only::is_fallback_only;
use crate::database::counts::is_no_extractor::is_no_extractor;
use crate::database::counts::is_size_exceeded::is_size_exceeded;
use crate::database::counts::tally_by_extension::tally_by_extension;
use crate::database::explore::DominantFileResult;

/// The file reads readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis, graph's `StoreGraphReader` and COBOL copybook lookup (crates/graph/src/graph), repo-state's
/// change count (crates/repo-state/src/engine/count_change_core.rs), tool-explore, tool-grep, tool-nav,
/// tool-node, and tool-support's `completeness/stored_not_indexed_count.rs`
/// (crates/tool-support/src/completeness/stored_not_indexed_count.rs), which reads `failed_parse_count`,
/// `no_extractor_count` and `fallback_only_count`.
/// On a single layer each method answers as the `Store` method of the same name.
pub trait FileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError>;
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError>;
    fn declared_test_paths(&self) -> Result<std::collections::HashSet<String>, StoreError> {
        Ok(self.all_files()?.into_iter().filter(|f| f.test_level.is_some()).map(|f| f.path).collect())
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError>;
    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError>;
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError>;

    /// The number of files the fork's `getIndexHealth` lists, as needing a re-index or as having parse errors
    /// (`::shared::missing_symbols`): the `not-indexed` files, whose symbols are missing. This default
    /// decodes every file of `all_files`, so implementors outside store compile unchanged; `Store` decodes only the
    /// rows its prefilter keeps, and `LayeredStore` merges its layers' counts.
    fn failed_parse_count(&self) -> Result<usize, StoreError> {
        Ok(self.all_files()?.iter().filter(|file| ::shared::missing_symbols(file).is_some()).count())
    }

    /// The number of files stored with no symbols because no extractor reads them
    /// (`is_no_extractor`), disjoint from `failed_parse_count`. This default decodes every file of `all_files`, so
    /// implementors outside store compile unchanged; `Store` decodes only the rows its prefilter keeps, and
    /// `LayeredStore` merges its layers' counts.
    fn no_extractor_count(&self) -> Result<usize, StoreError> {
        Ok(self.all_files()?.iter().filter(|file| is_no_extractor(file)).count())
    }

    /// The number of files read only by the fallback walker (`is_fallback_only`), disjoint from
    /// `failed_parse_count` and `no_extractor_count`. This default decodes every file of `all_files`, so implementors
    /// outside store compile unchanged; `Store` decodes only the rows its prefilter keeps, and `LayeredStore` merges
    /// its layers' counts.
    fn fallback_only_count(&self) -> Result<usize, StoreError> {
        Ok(self.all_files()?.iter().filter(|file| is_fallback_only(file)).count())
    }

    /// The files `no_extractor_count` counts, keyed by lowercase extension (`extension_key`); a file with no
    /// extension is left out. This default decodes every file of `all_files`, so implementors outside store compile
    /// unchanged; `Store` decodes only the rows its prefilter keeps, and `LayeredStore` merges its layers' maps.
    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        Ok(tally_by_extension(self.all_files()?.iter().filter(|file| is_no_extractor(file))))
    }

    /// The files `fallback_only_count` counts, keyed by lowercase extension (`extension_key`); a file with no
    /// extension is left out. This default decodes every file of `all_files`, so implementors outside store compile
    /// unchanged; `Store` decodes only the rows its prefilter keeps, and `LayeredStore` merges its layers' maps.
    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        Ok(tally_by_extension(self.all_files()?.iter().filter(|file| is_fallback_only(file))))
    }

    /// The paths of the files stored with no symbols because they are over the size limit (`is_size_exceeded`),
    /// disjoint from `failed_parse_count`, `no_extractor_count` and `fallback_only_count`, sorted and without repeats.
    /// Paths, not a count: tools keeps only those `source_files::is_code_file` accepts, since only source files count
    /// (SPEC rule 46), and a per-extension map would drop extensionless names such as `conf/routes`. This default
    /// decodes every file of `all_files`, so implementors outside store compile unchanged; `Store` decodes only the
    /// rows its prefilter keeps, and `LayeredStore` merges its layers' paths.
    fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        let mut paths: Vec<String> =
            self.all_files()?.into_iter().filter(is_size_exceeded).map(|file| file.path).collect();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
