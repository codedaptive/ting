//! `StoreLookupHost`: the `SymbolLookupHost` over the index database and its search sidecar.

use std::path::PathBuf;
use std::sync::Mutex;

use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;

use super::store_graph::StoreGraph;

/// A symbol lookup's reads over a `StoreGraph` (exact names from the store) and the node search (`search_nodes` over
/// the store's catalog and the search sidecar beside the index). Opened with `StoreLookupHost::open`.
///
/// The search keeps its catalog and its sidecar reader between calls, behind a lock, since `SymbolLookupHost` reads
/// through `&self` and both are brought up to date by each search. No sidecar (none written yet, or it was
/// discarded) is the fork with FTS5 unavailable: LIKE and fuzzy only; each search tries to open one again, which
/// costs a file check while there is no file, and an open while the file has no corpus yet.
///
/// **Errors.** Nothing panics. A sidecar that fails to open is kept as an error and the search goes on without it
/// (LIKE and fuzzy can still answer); a sidecar or candidate read that fails during FTS is not kept: that search falls
/// back silently and the next one opens the sidecar again (`search_nodes`); a `search_nodes` error (the catalog or
/// the hits could not be read) is kept and answers no hits. The first kept error waits for `take_search_error`.
/// Name and file reads fail to their neutral results as in `StoreGraph`, their errors through `graph().take_error()`.
pub struct StoreLookupHost {
    /// The reads by name and of files.
    pub(super) graph: StoreGraph,
    /// The index file, whose sidecar the search opens.
    pub(super) db_path: PathBuf,
    /// The search's project settings (project-name tokens, deprioritized paths); each call sets its own limit.
    pub(super) options: SearchOptions,
    /// The node catalog and the sidecar reader, `None` while there is no sidecar.
    pub(super) search: Mutex<(NodeCatalog, Option<SearchReader>)>,
    /// The first search error not yet taken.
    pub(super) search_error: Mutex<Option<String>>,
}
