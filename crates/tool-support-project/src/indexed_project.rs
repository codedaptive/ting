//! `IndexedProject`: the tools' open project.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use graph::graph::store_reader::StoreGraph;
use search::search::corpus::SearchReader;
use search::search::rank::{NodeCatalog, SearchOptions};
use source_files::DiskSource;
use store::Store;

use crate::IndexStat;

/// One indexed project as the server's open-project table holds it (`ProjectHandle`), opened by
/// `open_indexed_project`: its canonical root, the index read through a `StoreGraph`, the search sidecar's reader,
/// and the stat of the index files taken when it opened. Closing is dropping, as the table does; `close` does it
/// explicitly.
///
/// The `StoreGraph`'s `Store` never writes, so the server never takes the builder's lock: on a plain index
/// (`open`) it is a `Store::open_reader`; on an overlay (`open_overlay`) it is the overlay's handle over its base
/// stack, answering the merged view, and search reads the sidecar of the bottom index of the stack with the ids of the
/// nodes the layers hold over it (`layer_ids`) offered beside its hits.
///
/// No sidecar (none written yet, a format this Tessera cannot read, no corpus yet) is the fork with FTS5 unavailable:
/// search answers by LIKE and fuzzy only. `search` tries to open one again on each use while there is none.
pub struct IndexedProject {
    /// The canonical root the project was opened for.
    pub(super) root: PathBuf,
    /// The index file (`store::location::database_path` or `database_path_in` of the root): on an overlay, the overlay file.
    pub(super) db_path: PathBuf,
    /// The index whose search sidecar `search` reads: `db_path` on a plain index, the database of the bottom index of
    /// the stack on an overlay.
    pub(super) search_path: PathBuf,
    /// The graph and the store under it.
    pub(super) graph: StoreGraph,
    /// On an overlay, a second reader on the bottom index of the stack, which `layer_ids` compares the merged files
    /// with; `None` on a plain index.
    pub(super) base: Option<Store>,
    /// The last `layer_ids` answer with the merged store's revision it was read at; `None` until the first.
    pub(super) layer_ids: Mutex<Option<(u64, Arc<Vec<String>>)>>,
    /// The search sidecar's reader; `None` while there is none to read.
    pub(super) search: Mutex<Option<SearchReader>>,
    /// The store's node catalog the node search reads (`search_nodes`), loaded on the first search and reloaded when
    /// the store's revision moves. Locked after `search` whenever both are held.
    pub(super) catalog: Mutex<NodeCatalog>,
    /// The project's search settings: its name tokens (`derive_project_name_tokens`); each search sets its own kinds
    /// and limit.
    pub(super) search_options: SearchOptions,
    /// The source interface for this project's tree.
    pub(super) sources: DiskSource,
    /// The index files' stat when the project opened.
    pub(super) opened_stat: IndexStat,
}
