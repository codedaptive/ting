use shared::Edge;
use shared::Language;
use shared::NodeKind;
use shared::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_kit::StoreError;
use store_types::EdgeKey;
use store_types::ReferenceKey;
use store_types::SearchTotals;
use store_types::SynthesisReplaceReport;

/// The reference writes a writer makes, each naming its rows by key or by name. The writes that name rows by row id
/// (`Store::delete_references_by_row_id`, `Store::park_references`, `Store::replace_edges_with_references`) are
/// inherent on `Store`, outside this trait. On a single layer each method answers as the `Store` method of the same
/// name.
pub trait ReferenceWrites {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError>;
    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError>;
    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError>;
    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError>;
    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError>;
    fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError>;
}

/// The segment vocabulary read, a read of its own: deliberately not part of `IndexRead` or `CatalogReads`,
/// so implementers of those outside this crate (sync's fake index) are not broken by it. `Store` answers its own
/// table; `LayeredStore` answers the union of its base's and its overlay's.
pub trait SegmentVocabReads {
    /// At most `limit` `(segment, name)` pairs after `after`, in `(segment, name)` order; see
    /// `Store::name_segment_vocab_after`.
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError>;
}

/// The counts search's BM25 needs from one layer, net of the files a layer above it holds (`shadowed`), so layers
/// combine by addition: merged = the sum over layers of `layer.counts(paths held by the layers above it)`.
/// Terms and prefixes are FTS tokens already (`node_search_tokens`); phrase document frequency is
/// search's. On a single layer each method answers as the `Store` method of the same name.
pub trait StatsReads {
    /// Live nodes of this layer whose file_path is NOT in `shadowed` (empty: every live node), and their tokens.
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError>;
    /// One entry per distinct term given: how many of those nodes have that exact token.
    fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>, StoreError>;
    /// One entry per distinct prefix given: how many of those nodes have at least one token that starts with it
    /// (a node with several such tokens counts once). The empty prefix counts nodes with any token.
    fn prefix_document_counts(&self, prefixes: &[&str], shadowed: &[&str])
        -> Result<BTreeMap<String, u64>, StoreError>;
}

/// The reads a sync makes of the index beyond `IndexRead`: project metadata, the name set, the pending references of
/// the files it touched and the synthesis checks. Deliberately not part of `IndexRead`, so implementers of that
/// outside this crate (sync's fake index) are not broken by it, as with `SegmentVocabReads`. `Store` answers its own
/// tables; `LayeredStore` answers the stack's merged view. Each method answers as the `Store` method of the same
/// name. The resolution edge reads a sync's rebind makes are not here: their answer is edge row ids for a row-id
/// write, and they are inherent on `Store` (on the overlay write handle, layered row ids).
pub trait SyncReads {
    /// See `Store::metadata`.
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError>;
    /// See `Store::distinct_node_names`.
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError>;
    /// See `Store::pending_references_in_files_after`.
    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
    /// See `Store::has_synthesized_edges_touching_file`.
    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError>;
    /// See `Store::was_synthesis_input`.
    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError>;
}

/// The synthesis write a writer makes. On a single layer it answers as the `Store` method of the same name.
pub trait SynthesisWrites {
    fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError>;
}

/// The top-level signature read, a read of its own: deliberately not part of `IndexRead` or `NodeReads`, so
/// implementers of those outside this crate are not broken by it. `Store` answers one layer; `LayeredStore` answers
/// the stack, the base rows its overlay hides left out.
pub trait TopLevelSignatureReads {
    /// The signature of each node whose kind is one of `kinds`, whose language is one of `languages`, that is top
    /// level (`qualified_name == name`) and whose signature holds at least one of `names` as a case-sensitive
    /// substring; a node with no signature is never answered. Ordered by kind (its stored text), file path, start
    /// line and id, ascending and byte-wise. The fork's `getTopLevelSignaturesMentioning` has no `ORDER BY` and
    /// answers in scan order; its only caller asks whether any signature matches, so the order never changes that
    /// caller's answer. Any of the three lists empty answers nothing.
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError>;
}
