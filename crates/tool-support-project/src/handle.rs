//! Access the open project and release its readers.
use crate::IndexStat;
use crate::IndexedProject;
use graph_store::StoreGraph;
use search_api::SearchRead;
use graph_data::GraphError;
use tool_protocol::ProjectHandle;
use std::path::Path;
use std::sync::PoisonError;

impl ProjectHandle for IndexedProject {
    fn root(&self) -> &Path {
        &self.root
    }

    fn vcs(&self) -> Box<dyn ccvcslib::Vcs> {
        Box::new(shared_git::default_vcs())
    }

    fn count_changes(&self) -> Option<usize> {
        let scan = self.sources().load_scan_config(self.root());
        let counts = repo_state_freshness::count_changes_since_index(
            self.sources(), self.root(), ProjectHandle::graph(self), &scan,
        ).ok()?;
        Some(counts.added + counts.modified + counts.removed)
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

    fn has_base(&self) -> bool {
        self.base.is_some()
    }

    fn take_error(&self) -> Option<GraphError> {
        self.graph.take_error().map(Into::into)
    }

    fn record_error(&self, error: GraphError) {
        self.graph.record_error(error.into());
    }
}

impl IndexedProject {
    /// Return the index file sizes and timestamps captured at open.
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
