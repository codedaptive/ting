//! `StoreGraph::open`.

use std::path::Path;

use ::store_handle::Store;
use ::store_kit::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// Open the index at `path` for reading (`Store::open_reader`: a missing file is `StoreError::NoIndex` and is
    /// not created; an overlay file, at any recorded version, is `StoreError::OverlayNeedsBase`, which carries its
    /// path; a file of another format version that is not an overlay is `StoreError::SchemaVersion`).
    pub fn open(path: &Path) -> Result<StoreGraph, StoreError> {
        Ok(StoreGraph::from_store(Store::open_reader(path)?))
    }
}
