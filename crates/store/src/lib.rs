//! Store: Tessera's index database, on PersistenceKit. It holds the format (`schema`), the
//! database itself (`Store`: open, write, look up, delete, count), where the index file is, the mapping between
//! `::shared` types and column values, and the tails failed references are parked under.
//! The database API includes `Store` and re-exported types such as `TruncateOutcome`, `IndexCompletion` (whether
//! an index's last job finished, beside its write count) and `StateRead` (an answer read from one state of the index,
//! with each layer's `LayerState`, tried up to `STATE_READ_TRIES` times), as well as the free WAL functions
//! `checkpoint_wal_only` and `resolve_wal_heal_bytes`.
//! The read API is `IndexRead` and its parts (`IndexLayer`, `NodeReads`, `EdgeReads`, `FileReads`, `ReferenceReads`,
//! `CountReads`, `CatalogReads`, `StatsReads`): the reads a reader can make of the index, with `Store` as a single
//! layer. `StatsReads` answers BM25 counts in `SearchTotals` and per-term maps, over the tokens
//! `node_search_tokens` gives a node. `SegmentVocabReads` reads the segment vocabulary page by page: a read outside
//! `IndexRead`, so implementers of `IndexRead` need not answer it. `TopLevelSignatureReads` answers the signatures of
//! top-level nodes that mention a name, a read outside `IndexRead` too. `SyncReads` is the same for the reads a sync
//! makes beyond `IndexRead`: metadata, the node names, pending references by file, the synthesis checks.
//! The write API is `IndexWrite` and its parts (`FileWrites`, `EdgeWrites`, `ReferenceWrites`, `MetadataWrites`,
//! `SynthesisWrites`): the writes a writer makes, naming rows by key, path or name, never by rowid, with `Store` as a
//! single layer. `Store`'s own methods outside it may take row ids.
//! `LayeredStore` is an overlay store file stacked over a base (`OverlayBase`: a `Store` or another `LayeredStore`),
//! pinned to the base content revision it was built over. Graph reads return `GraphError::StaleLayer` once the
//! base moves on. Concrete store operations report the same failure as `StoreError::StaleLayer`.

pub use store_kit::wsl;
pub use store_location as location;
pub use store_tails as reference_tail;
pub mod schema {
    pub use ::store_schema::{
        store_schema, BASE_CONTENT_REVISION_KEY, COPIED_IN_KEY, INDEXED_AT_COMMIT_KEY, INDEX_INCOMPLETE_KEY,
        LAYER_KIND_INDEX, LAYER_KIND_KEY, LAYER_KIND_OVERLAY, STORE_KIT_ID, STORE_SCHEMA_VERSION, WRITE_COUNT_KEY,
    };
}
pub mod row {
    pub use store_row::{
        catalog_node_from_row, edge_from_row, edge_to_columns, file_record_from_row, file_record_to_columns,
        node_from_row, node_to_columns, sql_row, storage_values, unresolved_reference_from_row,
        unresolved_reference_to_columns, ColumnSource, KitRow, RowError, SqlValue, ABSENT_COORDINATE,
    };
}
pub use graph_api::{
    CatalogReads, CountReads, EdgeReads, EdgeWrites, FailedParseCountAt, FailedReferencesBase, FileReads, FileWrites,
    IndexLayer, IndexRead, IndexWrite, LayerDepth, LayerStamps, LayeredRowIds, MetadataWrites, NodeReads, OverlayBase,
    ReferenceReads, ReferenceWrites, SegmentVocabReads, StatsReads, SyncReads, SynthesisWrites, TopLevelSignatureNodes,
    TopLevelSignatureReads,
};
pub use graph_data::node_search_tokens;
pub use graph_data::CatalogNode;
pub use graph_data::{
    BatchReport, DominantFileResult, EdgeKey, GraphCounts, IndexCompletion, LayerState, NameSubstringMatch,
    NameSubstringOptions, ReferenceKey, ReplaceReport, SearchTotals, StoreBatch, SynthesisReplaceReport,
};
pub use graph_data::{GraphError, LayerId};
pub use store_handle::Store;
pub use store_kit::StoreError;
pub use store_overlay::LayeredStore;
pub use store_types::{ImportInto, ResolutionEdge, ResolveBatchReport, StateRead, STATE_READ_TRIES};
pub use store_wal::{checkpoint_wal_only, resolve_wal_heal_bytes, TruncateOutcome, WAL_HEAL_THRESHOLD_BYTES};
