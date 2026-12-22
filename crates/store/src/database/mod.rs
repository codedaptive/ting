//! The index database on PersistenceKit: `Store`, opened by the one writer (the builder) or by readers (the
//! server); batched writes in one transaction; the lookups other crates need, as Kit predicates on plain indexes
//! (design note `store-core-design.md`, section 5); deleting a file's rows for a sync; replacing the synthesized
//! edges and the files synthesis read (`synthesis`); counts; the node catalog and revision a search sidecar reads;
//! the BM25 counts kept beside the nodes (`search_counts`); the word segments of node names, and reading, clearing,
//! pruning and healing them (`segment_vocab`); the keys rows are named by instead of row ids (`keys`);
//! the WAL heal a writer open runs (`wal`); the index's state, its write count, incomplete and copied-in marks,
//! and reading from one state of it (`index_state`);
//! the read traits a reader can read the index through (the segment vocabulary's, `SegmentVocabReads`, among them)
//! and the write traits a writer can write it through, which `Store` implements as a single layer (`layered`);
//! `LayeredStore`, an overlay store file stacked over a base it is pinned to, and `OverlayBase`, what it can be
//! stacked over (`overlay`). One folder per part; every `Store` method is one file in its part's folder.

mod base;
mod counts;
mod explore;
mod index_state;
mod keys;
mod layered;
mod now_millis;
mod overlay;
mod query;
mod reads;
mod search;
mod search_counts;
mod segment_vocab;
mod shared_reader;
mod synthesis;
mod wal;
mod writes;
pub(crate) use base::kit_admission::kit_admission;
pub(crate) use base::kit_refused_foreign_file::kit_refused_foreign_file;
#[cfg(test)]
pub(crate) use base::kit_storage::kit_storage;
pub(crate) use base::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
#[cfg(any(test, feature = "test-support"))]
pub use base::open_connections::open_connections;
pub use base::Store;
pub use base::StoreError;
pub use counts::GraphCounts;
pub use explore::DominantFileResult;
pub use explore::NameSubstringMatch;
pub use explore::NameSubstringOptions;
pub use index_state::IndexCompletion;
pub use index_state::LayerState;
pub use index_state::StateRead;
pub use index_state::STATE_READ_TRIES;
pub use keys::EdgeKey;
pub use keys::ReferenceKey;
pub use layered::CatalogReads;
pub use layered::CountReads;
pub use layered::EdgeReads;
pub use layered::EdgeWrites;
pub use layered::FileReads;
pub use layered::FileWrites;
pub use layered::IndexLayer;
pub use layered::IndexRead;
pub use layered::IndexWrite;
pub use layered::LayerId;
pub use layered::MetadataWrites;
pub use layered::NodeReads;
pub use layered::ReferenceReads;
pub use layered::ReferenceWrites;
pub use layered::SegmentVocabReads;
pub use layered::StatsReads;
pub use layered::SynthesisWrites;
pub use layered::SyncReads;
pub use layered::TopLevelSignatureReads;
pub use overlay::LayeredStore;
pub use overlay::OverlayBase;
pub use reads::ImportInto;
pub use reads::ResolutionEdge;
pub use search::CatalogNode;
pub use search_counts::node_search_tokens;
pub use search_counts::SearchTotals;
pub use shared_reader::{open_shared_base_reader, open_shared_layer_reader, STORE_READERS};
pub use synthesis::SynthesisReplaceReport;
pub use wal::checkpoint_wal_only;
pub use wal::resolve_wal_heal_bytes;
pub use wal::TruncateOutcome;
pub use wal::WAL_HEAL_THRESHOLD_BYTES;
pub use writes::BatchReport;
pub use writes::ColdResolvedReport;
pub use writes::ReplaceReport;
pub use writes::StopOutcome;
pub use writes::ResolveBatchReport;
pub use writes::StoreBatch;
#[cfg(test)]
mod now_millis_tests;
#[cfg(test)]
mod test_references;
#[cfg(test)]
mod test_store;
