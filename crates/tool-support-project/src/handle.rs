//! Access the open project and release its readers.
use crate::IndexStat;
use crate::IndexedProject;
use graph::graph::store_reader::StoreGraph;
use tool_protocol::ProjectHandle;
use std::collections::HashSet;
use std::path::Path;
use std::sync::PoisonError;

impl ProjectHandle for IndexedProject {
    fn root(&self) -> &Path {
        &self.root
    }

    fn index(&self) -> &dyn graph_api::IndexRead {
        self.graph.store()
    }

    fn with_resolution(&self, visit: &mut dyn FnMut(&dyn resolve_base_model::context::ResolutionContext))
        -> Result<(), String>
    {
        let ctx = resolve_base_store::StoreContext::new(self.graph.store(), &self.root);
        visit(&ctx);
        match ctx.errors.take() {
            Some(error) => Err(error.to_string()),
            None => Ok(()),
        }
    }
}

impl IndexedProject {
    /// The index database file the project reads: on an overlay, the overlay file.
    pub fn db_path(&self) -> &Path {
        &self.db_path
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
    /// True on an overlay opened over its base stack (`open_overlay`), false on a plain index (`open`).
    pub fn has_base(&self) -> bool {
        self.base.is_some()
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

impl IndexedProject {
    pub fn project_name_tokens(&self) -> Option<&HashSet<String>> {
        self.search_options.project_name_tokens.as_ref()
    }
}
