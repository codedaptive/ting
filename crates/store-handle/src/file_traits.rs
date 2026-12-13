use crate::Store;
use shared::FileRecord;
use shared::Node;
use std::collections::BTreeMap;
use store_counts::fallback_only_rows;
use store_counts::merge_extension_counts;
use store_counts::missing_symbols_count;
use store_counts::no_extractor_rows;
use store_counts::tally_by_extension;
use store_kit::StoreError;
use store_query::text_in_chunks;
use store_graph_adapter::native::FailedParseCountAt;
use store_graph_adapter::native::FileReads;
use store_graph_adapter::native::FileWrites;
use store_types::BatchReport;
use store_types::DominantFileResult;
use store_types::ReplaceReport;
use store_types::StoreBatch;

/// Each method calls the inherent method of the same name.
impl FileReads for Store {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        Store::all_files(self)
    }

    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        Store::file_by_path(self, path)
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

/// Each method calls the inherent method of the same name.
impl FileWrites for Store {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        Store::write_batch(self, batch)
    }

    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
        Store::replace_file_rows(self, paths, batch)
    }

    fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        Store::delete_file_rows(self, path)
    }
}

/// On an overlay write handle (`LayeredStore::into_store`), the stack's answer (`FailedParseCountAt for
/// LayeredStore`). Otherwise one query over `files` per `IN_CHUNK` paths (`text_in_chunks`), by the per-file rule
/// the matching whole uses: `Store::failed_parse_count`'s (`missing_symbols_count`), the no-extractor count's and
/// map's (`no_extractor_rows`) and the fallback-only count's and map's (`fallback_only_rows`); no paths run no query.
impl FailedParseCountAt for Store {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.failed_parse_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += missing_symbols_count(self.db(), Some(chunk))?;
        }
        Ok(count)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.no_extractor_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += no_extractor_rows(self.db(), Some(chunk))?.len();
        }
        Ok(count)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.fallback_only_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += fallback_only_rows(self.db(), Some(chunk))?.len();
        }
        Ok(count)
    }

    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.no_extractor_counts_by_extension_at(paths);
        }
        let mut counts = BTreeMap::new();
        for chunk in text_in_chunks("files", "path", paths) {
            merge_extension_counts(&mut counts, tally_by_extension(&no_extractor_rows(self.db(), Some(chunk))?));
        }
        Ok(counts)
    }

    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.fallback_only_counts_by_extension_at(paths);
        }
        let mut counts = BTreeMap::new();
        for chunk in text_in_chunks("files", "path", paths) {
            merge_extension_counts(&mut counts, tally_by_extension(&fallback_only_rows(self.db(), Some(chunk))?));
        }
        Ok(counts)
    }
}
