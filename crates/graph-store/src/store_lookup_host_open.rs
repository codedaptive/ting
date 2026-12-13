//! `StoreLookupHost::open`.

use std::path::Path;
use std::sync::Mutex;

use ::store::StoreError;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;

use super::store_graph::StoreGraph;
use super::store_lookup_host::StoreLookupHost;

impl StoreLookupHost {
    /// Open the index at `path` for reading (`StoreGraph::open`, so the same errors). `options` holds the project's
    /// search settings; its limit is replaced by each search's. The catalog loads and the sidecar opens on the first
    /// search, not here.
    pub fn open(path: &Path, options: SearchOptions) -> Result<StoreLookupHost, StoreError> {
        Ok(StoreLookupHost {
            graph: StoreGraph::open(path)?,
            db_path: path.to_path_buf(),
            options,
            search: Mutex::new((NodeCatalog::default(), None)),
            search_error: Mutex::new(None),
        })
    }
}
