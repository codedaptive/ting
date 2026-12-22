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
//! pinned to the base content revision it was built over; `StoreError::StaleLayer` refuses its reads once the base
//! moves on.

mod database;
pub mod location;
pub mod reference_tail;
pub mod row;
pub mod schema;
mod sqlite_memstatus_off;
pub mod wsl;
pub use sqlite_memstatus_off::sqlite_memstatus_off;
pub use database::checkpoint_wal_only;
pub use database::node_search_tokens;
#[cfg(any(test, feature = "test-support"))]
pub use database::open_connections;
pub use database::open_shared_base_reader;
pub use database::open_shared_layer_reader;
pub use database::resolve_wal_heal_bytes;
pub use database::BatchReport;
pub use database::ColdResolvedReport;
pub use database::CatalogNode;
pub use database::CatalogReads;
pub use database::CountReads;
pub use database::DominantFileResult;
pub use database::EdgeKey;
pub use database::EdgeReads;
pub use database::EdgeWrites;
pub use database::FileReads;
pub use database::FileWrites;
pub use database::GraphCounts;
pub use database::ImportInto;
pub use database::IndexCompletion;
pub use database::LayerState;
pub use database::IndexLayer;
pub use database::IndexRead;
pub use database::IndexWrite;
pub use database::LayeredStore;
pub use database::LayerId;
pub use database::MetadataWrites;
pub use database::NameSubstringMatch;
pub use database::NameSubstringOptions;
pub use database::NodeReads;
pub use database::OverlayBase;
pub use database::ReferenceKey;
pub use database::ReferenceReads;
pub use database::ReferenceWrites;
pub use database::ReplaceReport;
pub use database::StopOutcome;
pub use database::ResolveBatchReport;
pub use database::SegmentVocabReads;
pub use database::StateRead;
pub use database::STATE_READ_TRIES;
pub use database::ResolutionEdge;
pub use database::SearchTotals;
pub use database::Store;
pub use database::StoreBatch;
pub use database::StatsReads;
pub use database::StoreError;
pub use database::STORE_READERS;
pub use database::SynthesisReplaceReport;
pub use database::SynthesisWrites;
pub use database::SyncReads;
pub use database::TopLevelSignatureReads;
pub use database::TruncateOutcome;
pub use database::WAL_HEAL_THRESHOLD_BYTES;
#[cfg(test)]
mod test_dir;
