//! Route each store operation to its own database or to the merged stack.

use shared::{Edge, Language, Node, UnresolvedReference};
use store_connection::Database;
use store_kit::StoreError;
use store_graph_adapter::native::{IndexWrite, OverlayBase};
use store_types::{BatchReport, IndexCompletion, ResolutionEdge, ResolveBatchReport, StoreBatch};

mod bulk;
mod bulk_retry;
mod catalog;
mod connection;
mod counts;
mod edges;
mod file_traits;
mod files;
mod graph_traits;
mod jobs;
mod layer_ids;
mod nodes;
mod parking;
mod reference_traits;
mod references;
mod resolve;
mod search;
mod sync;
mod vocabulary;

pub(crate) use bulk::{bracket_error, window_busy_pause};

/// Tessera's index database at one path, open on one PersistenceKit SQLite connection. A writer
/// (`Store::open_writer`, the builder) creates or migrates the file and may write; a reader (`Store::open_reader`,
/// the server) writes no rows, schema or version; its Kit connection switches a non-WAL SQLite file to WAL. Both
/// refuse an overlay's file (`StoreError::OverlayNeedsBase`), which opens only as a `LayeredStore` over its base; the
/// overlay write handle, a `Store` that answers for a whole stack, is made by `LayeredStore::into_store`.
/// Calls on one `Store` share its one connection but are not all serialised against each other.
/// The lock protects the connection swap after a failed commit and the WAL operations.
/// A server that wants reads side by side opens several readers.
pub struct Store {
    source: Source,
}

enum Source {
    File(Database),
    Layer(Box<dyn LayerOps>),
}

impl Store {
    fn layer(&self) -> Option<&dyn LayerOps> {
        match &self.source {
            Source::File(_) => None,
            Source::Layer(stack) => Some(stack.as_ref()),
        }
    }

    fn db(&self) -> &Database {
        match &self.source {
            Source::File(db) => db,
            Source::Layer(stack) => stack.overlay().db(),
        }
    }
}

/// The live connection of the file at the top of this stack.
pub fn database(store: &Store) -> &Database {
    store.db()
}

/// A handle answering for one open file.
pub fn from_database(db: Database) -> Store {
    Store { source: Source::File(db) }
}

/// Route reads and writes through the overlay while keeping a single owner of its connection.
pub fn from_layer(stack: Box<dyn LayerOps>) -> Store {
    Store { source: Source::Layer(stack) }
}

/// Operations a store handle routes to a stack in addition to the public read and write traits.
pub trait LayerOps: OverlayBase + IndexWrite {
    fn overlay(&self) -> &Store;
    fn close_overlay(self: Box<Self>) -> Result<(), StoreError>;
    fn begin_index_job(&self, updated_at: i64) -> Result<(), StoreError>;
    fn completion(&self) -> Result<IndexCompletion, StoreError>;
    fn copied_in(&self) -> Result<bool, StoreError>;
    fn own_completion(&self) -> Result<IndexCompletion, StoreError>;
    fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError>;
    fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError>;
    fn write_count(&self) -> Result<u64, StoreError>;
    fn layered_resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError>;
    fn layered_resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError>;
    fn layered_resolution_edges_through(
        &self,
        file_path: &str,
        names: &[&str],
    ) -> Result<Vec<(ResolutionEdge, String)>, StoreError>;
    fn layered_failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError>;
    fn layered_park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError>;
    fn layered_delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError>;
    fn layered_delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError>;
    fn layered_persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError>;
    fn layered_replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError>;
    fn prune_name_segment_vocab(&self) -> Result<(), StoreError>;
    fn heal_segment_vocab_if_empty(
        &self,
        before_write: Box<dyn FnOnce() -> Result<(), StoreError> + '_>,
    ) -> Result<bool, StoreError>;
}

store_graph_adapter::implement_graph!(crate::Store);
