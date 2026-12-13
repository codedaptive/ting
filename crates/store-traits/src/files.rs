use shared::FileRecord;
use shared::Node;
use std::collections::BTreeMap;
use store_counts::is_fallback_only;
use store_counts::is_no_extractor;
use store_counts::is_size_exceeded;
use store_counts::tally_by_extension;
use store_kit::LayerId;
use store_kit::StoreError;
use store_types::BatchReport;
use store_types::DominantFileResult;
use store_types::ReplaceReport;
use store_types::StoreBatch;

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

/// The file-row writes a writer makes: a batch, a sync's replace of files' rows, and a file's delete. On a single
/// layer each method answers as the `Store` method of the same name.
pub trait FileWrites {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError>;
    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError>;
    fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError>;
}

/// Which layer this is and how far it has moved on. Read today: `revision` by the search sidecar's freshness checks
/// (crates/index/src/search/check_search.rs, stamp_search.rs; crates/search/src/search/rank/node_catalog_refresh.rs)
/// and `last_indexed_at` by the status tool (crates/tool-status/src/handlers/status/read_status_facts_with_measure.rs).
/// On a single layer each change stamp answers as the `Store` method of the same name.
pub trait IndexLayer {
    /// The layer's identity: its database file.
    fn layer_id(&self) -> LayerId;
    /// Moves on with every committed write transaction (`Store::revision`).
    fn revision(&self) -> Result<u64, StoreError>;
    /// Moves on only when a commit changed index rows (`Store::content_revision`).
    fn content_revision(&self) -> Result<u64, StoreError>;
    /// The greatest file `indexed_at`, or `None` with no files (`Store::last_indexed_at`).
    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError>;
}
