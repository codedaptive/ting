use crate::Store;
use graph_api::CountReads;
use graph_api::FileReads;
use graph_data::GraphCounts;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::NodeKind;
use std::collections::BTreeMap;
use store_kit::StoreError;

impl Store {
    /// The number of nodes, edges, files and pending references: four `COUNT(*)`s, the last on the partial `idx_unresolved_pending_id`.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`CountReads for LayeredStore`).
    pub fn counts(&self) -> Result<GraphCounts, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(CountReads::counts(layer)?);
        }
        store_counts::counts(self.db())
    }

    /// The number of nodes of each kind that has any, in `NodeKind::ALL` order (the fork's `getStats` `nodesByKind`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`CountReads
    /// for LayeredStore`).
    pub fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(CountReads::node_kind_counts(layer)?);
        }
        store_counts::node_kind_counts(self.db())
    }

    /// The number of edges of each kind that has any, in `EdgeKind::ALL` order (the fork's `getStats` `edgesByKind`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`CountReads
    /// for LayeredStore`).
    pub fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(CountReads::edge_kind_counts(layer)?);
        }
        store_counts::edge_kind_counts(self.db())
    }

    /// The number of files of each language that has any, in `Language::ALL` order (the fork's `getStats`
    /// `filesByLanguage`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`CountReads
    /// for LayeredStore`).
    pub fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(CountReads::file_language_counts(layer)?);
        }
        store_counts::file_language_counts(self.db())
    }

    /// `(language, files, parsed)` for each language with at least one file, ordered by the language's text
    /// (`Language::as_str` byte order), as the fork's `getParsedFileCounts` (src/db/queries.ts). A file is parsed
    /// when its `node_count > 1` or `nodes` holds a node in it (`file_path` = its path) whose kind is not `file`.
    /// PersistenceKit has no `GROUP BY`, so each language is counted on its own: the files with `node_count > 1`
    /// by one count, the rest by one batched probe of `nodes` per chunk of their paths, never one per file.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`CountReads
    /// for LayeredStore`).
    pub fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(CountReads::parsed_file_counts(layer)?);
        }
        store_counts::parsed_file_counts(self.db())
    }

    /// The number of files the fork's `getIndexHealth` lists, as needing a re-index or as having parse errors
    /// (`::shared::missing_symbols`): the `not-indexed` files, whose symbols are missing. The rows a
    /// prefilter keeps are decoded and the rule applied to each (`missing_symbols_count`); it is not a single
    /// `COUNT`. On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`FileReads for LayeredStore`).
    pub fn failed_parse_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(FileReads::failed_parse_count(layer)?);
        }
        store_counts::failed_parse_count(self.db())
    }

    /// The number of files stored with no symbols because no extractor reads their language
    /// (`is_no_extractor`), disjoint from `failed_parse_count`. The rows a prefilter keeps are decoded and the rule
    /// applied to each (`no_extractor_rows`); it is not a single `COUNT`. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn no_extractor_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(FileReads::no_extractor_count(layer)?);
        }
        store_counts::no_extractor_count(self.db())
    }

    /// The files `no_extractor_count` counts, keyed by lowercase extension (`extension_key`); a file with no
    /// extension is left out, so the sum over the map can be less than the count. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(FileReads::no_extractor_counts_by_extension(layer)?);
        }
        store_counts::no_extractor_counts_by_extension(self.db())
    }

    /// The number of files read only by the fallback walker (`is_fallback_only`), disjoint from
    /// `failed_parse_count` and `no_extractor_count`. The rows a prefilter keeps are decoded and the rule applied to
    /// each (`fallback_only_rows`); it is not a single `COUNT`. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn fallback_only_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(FileReads::fallback_only_count(layer)?);
        }
        store_counts::fallback_only_count(self.db())
    }

    /// The files `fallback_only_count` counts, keyed by lowercase extension (`extension_key`); a file with no
    /// extension is left out, so the sum over the map can be less than the count. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(FileReads::fallback_only_counts_by_extension(layer)?);
        }
        store_counts::fallback_only_counts_by_extension(self.db())
    }

    /// The paths of the files `is_size_exceeded` marks, sorted and without repeats. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(FileReads::size_exceeded_paths(layer)?);
        }
        store_counts::size_exceeded_paths(self.db())
    }
}
