//! Access the open project and release its readers.
use store::StateRead;
use crate::IndexStat;
use crate::IndexedProject;
use graph::graph::store_reader::StoreGraph;
use search_api::SearchRead;
use graph_api::{GraphError, LayerId, LayerState};
use tool_protocol::ProjectHandle;
use std::path::Path;
use std::sync::PoisonError;

impl ProjectHandle for IndexedProject {
    fn root(&self) -> &Path {
        &self.root
    }

    fn graph(&self) -> &dyn graph_api::ProjectGraph {
        self.graph.store()
    }

    fn sources(&self) -> &dyn source_api::SourceAccess {
        &self.sources
    }

    fn search(&self) -> &dyn SearchRead {
        self
    }

    /// The ids of the merged view's nodes in every path the layers hold over the bottom index: a path whose merged
    /// file record's content hash differs from the bottom index's, or that the bottom index lacks. A path a layer
    /// deletes needs none, since the merged reads already hide its rows below. Empty on a plain index. Cached on the
    /// merged store's revision, so it is read again only after the overlay moves.
    ///
    /// A store error comes back as its text: on a layer whose pin no longer matches the layer below, the
    /// `StoreError::StaleLayer` that asks to rebuild the overlay.
    fn layer_ids(&self) -> Result<std::sync::Arc<Vec<String>>, String> {
        let Some(base) = self.base.as_ref() else {
            return Ok(std::sync::Arc::default());
        };
        let merged = self.graph.store();
        let revision = merged.revision().map_err(|e| e.to_string())?;
        let mut slot = self.layer_ids.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, ids)) = slot.as_ref() {
            if *cached == revision {
                return Ok(std::sync::Arc::clone(ids));
            }
        }
        let ids = std::sync::Arc::new(crate::read::read_layer_ids(merged, base).map_err(|e| e.to_string())?);
        *slot = Some((revision, std::sync::Arc::clone(&ids)));
        Ok(ids)
    }

    fn reader(&self) -> &dyn graph_reader::GraphReader {
        &self.graph
    }

    fn db_path(&self) -> &Path {
        &self.db_path
    }

    fn has_base(&self) -> bool {
        self.base.is_some()
    }

    fn db_size_bytes(&self) -> u64 {
        crate::stat_index(&self.db_path).db_bytes
    }

    fn wal_size_bytes(&self) -> u64 {
        self.graph.store().wal_size_bytes()
    }

    fn completion(&self) -> Result<graph_api::IndexCompletion, GraphError> {
        self.graph.store().completion().map_err(Into::into)
    }

    fn copied_in(&self) -> Result<bool, GraphError> {
        self.graph.store().copied_in().map_err(Into::into)
    }

    fn take_error(&self) -> Option<GraphError> {
        self.graph.take_error().map(Into::into)
    }

    fn record_error(&self, error: GraphError) {
        self.graph.record_error(error.into());
    }

    fn snapshot(&self, read: &mut dyn FnMut()) -> Result<store::StateRead<()>, GraphError> {
        self.graph.store().read_one_state(|_| Ok(read())).map_err(Into::into)
    }

    fn failed_references_with_full_name(&self, names: &[&str])
        -> Result<Vec<(shared::UnresolvedReference, shared::Node)>, GraphError>
    {
        self.graph.store().failed_references_with_full_name(names).map_err(Into::into)
    }

    /// The layer that is behind and the states of every layer of an overlay's stack, top first, when the graph's
    /// store's change stamp (`Store::revision`, which checks each layer's pin) fails with `store::StoreError::StaleLayer`: a
    /// layer was built over a base revision that has since moved (SPEC-codegraph-server rule 11, No mixed revisions).
    /// The behind layer is the error's `layer`: in a stack a behind middle layer's error passes up unchanged through
    /// the top's pin check, so it names the middle layer, not the top. The states come from a read in one state that
    /// reads no rows (`Store::read_one_state`), whose stamps check no pin. `None` on a plain index, when the stamp
    /// answers, when it fails with any other error, or when the states cannot be read.
    fn stale_layer_states(&self) -> Option<(LayerId, Vec<LayerState>)> {
        self.base.as_ref()?;
        let store = self.graph().store();
        let Err(store::StoreError::StaleLayer { layer, .. }) = store.revision() else {
            return None;
        };
        match store.read_one_state(|_| Ok(())).ok()? {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => Some((layer, states)),
        }
    }
}

impl IndexedProject {
    /// The index files' stat taken as the project opened; `stat_index(self.db_path())` is the stat now.
    pub fn opened_stat(&self) -> IndexStat {
        self.opened_stat
    }
}

impl IndexedProject {
    /// The project's graph; `graph().store()` is the store under it.
    pub fn graph(&self) -> &StoreGraph {
        &self.graph
    }
}

impl IndexedProject {
    /// Drop the sidecar reader and close the store, reporting the store's answer. The server's table closes
    /// a project by dropping its last reference, which does the same without the report.
    pub fn close(self) -> Result<(), String> {
        drop(self.search.into_inner().unwrap_or_else(PoisonError::into_inner));
        self.graph.close().map_err(|err| err.to_string())
    }
}
