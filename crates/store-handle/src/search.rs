use crate::Store;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_kit::StoreError;
use store_graph_adapter::native::FileReads;
use store_graph_adapter::native::NodeReads;
use store_graph_adapter::native::StatsReads;
use store_types::DominantFileResult;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;
use store_types::SearchTotals;

impl Store {
    /// The first useful file ranked by in-file edges (descending), then path, with its useful runner-up's count.
    /// None if no useful file reaches 20 edges. Tests, examples and generated files are filtered by the store.
    ///
    /// Only readers retain a revision-keyed memo, including None. Writers always compute, including inside
    /// an open transaction, so a rolled-back read cannot survive as a cached answer. New stores start empty and
    /// reconnect drops the memo. Metadata-only writes and rollbacks leave the graph and its revision unchanged.
    /// The memo lock is held only to read or insert the entry, so a reader computing does not hold up another
    /// reader's memo lookup; two readers that miss at the same revision may both compute the same answer.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads
    /// for LayeredStore`).
    pub fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        if let Some(layer) = self.layer() {
            return FileReads::dominant_file(layer);
        }
        store_explore::dominant_file(self.db())
    }

    /// Only candidate paths whose stored `files.generated` flag is 1, not generated-looking path names.
    /// Deduplicated and probed in chunks of 500, as in the fork. A schema without the column yields no flags,
    /// leaving callers' path conventions intact. Missing schema is checked again, so later migrations are seen.
    pub fn generated_paths_among(&self, paths: &[&str]) -> Result<BTreeSet<String>, StoreError> {
        store_explore::generated_paths_among(self.db(), paths)
    }

    /// `name LIKE '%' + substring + '%'`, with optional NOT LIKE prefix exclusion, kinds and languages.
    /// SQLite interprets `%` and `_` as wildcards, folds ASCII case only, and propagates read errors.
    /// Shorter names precede longer ones; equal lengths retain the statement's scan order, never lexical order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        if let Some(layer) = self.layer() {
            return NodeReads::nodes_by_name_substring(layer, substring, options);
        }
        store_explore::nodes_by_name_substring(self.db(), substring, options)
    }

    /// Refuse a reader (`StoreError::ReadOnly`, nothing changed), then in one `Database::write_transaction`: delete
    /// every `search_lengths` and `search_terms` row, write the counts of every stored node
    /// (`write_node_search_counts`), and clear the pending flag (`clear_search_counts_pending`). An error rolls all
    /// of it back and leaves the flag as it was. A new index is flagged by its writer open and its batches write no
    /// counts, so the caller runs this once the index is built; the count reads refuse until it commits. Every node
    /// is read in one query.
    pub fn fill_search_counts(&self) -> Result<(), StoreError> {
        store_bm25::fill_search_counts(self.db())
    }

    /// The live nodes whose file is not in `shadowed` (empty: every live node) and the sum of their token counts,
    /// from `search_lengths`. `documents` is a `COUNT(*)`; `tokens` reads `length` of every such row (the Kit has
    /// no `SUM`), so it costs one row per live node. Shadowed files are counted out per chunk of paths; repeated
    /// and unknown paths change nothing. `StoreError::Unreadable` while the counts are not built
    /// (`require_search_counts`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`StatsReads
    /// for LayeredStore`).
    pub fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        if let Some(layer) = self.layer() {
            return StatsReads::search_totals(layer, shadowed);
        }
        store_bm25::search_totals(self.db(), shadowed)
    }

    /// One entry per distinct term of `terms`: how many live nodes whose file is not in `shadowed` have that exact
    /// token (`search_terms` holds a node's distinct tokens, so a node counts once however often the term occurs).
    /// Terms are FTS tokens already; matching is exact text equality, and an unmatched term maps to 0. One indexed
    /// `COUNT(*)` per term, plus one per term and chunk of shadowed paths. `StoreError::Unreadable` while the counts
    /// are not built (`require_search_counts`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`StatsReads
    /// for LayeredStore`).
    pub fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>, StoreError> {
        if let Some(layer) = self.layer() {
            return StatsReads::term_document_counts(layer, terms, shadowed);
        }
        store_bm25::term_document_counts(self.db(), terms, shadowed)
    }

    /// One entry per distinct prefix of `prefixes`: how many live nodes whose file is not in `shadowed` have at
    /// least one token starting with it (byte prefix, as `str::starts_with`); a node with several such tokens counts
    /// once, and an unmatched prefix maps to 0. The empty prefix counts the nodes with any token (`length > 0`).
    /// Each other prefix is one range read of `(node_id, file_path)` on `idx_search_terms_term`
    /// (`prefix_upper_bound`), counted distinct by node in memory with shadowed files left out. `StoreError::Unreadable`
    /// while the counts are not built (`require_search_counts`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`StatsReads
    /// for LayeredStore`).
    pub fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        if let Some(layer) = self.layer() {
            return StatsReads::prefix_document_counts(layer, prefixes, shadowed);
        }
        store_bm25::prefix_document_counts(self.db(), prefixes, shadowed)
    }
}
