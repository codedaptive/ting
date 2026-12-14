//! A project built entirely from in-memory rows and sources.
mod table;
pub use table::{open_fake_project, Table};

use graph_api::{EdgeReads, FileReads, NodeReads, FileWrites, GraphError, IndexCompletion, IndexLayer, LayerId, LayerState, StoreBatch};
use graph_memory::MemoryGraph;
use graph_reader::{GraphReader, InMemoryGraph};
use search_api::SearchRead;
use search_memory::MemorySearch;
use shared_model::{Node, UnresolvedReference};
use source_memory::MemorySource;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use store_types::StateRead;
use tool_protocol::ProjectHandle;

/// One independent read-only fixture.
pub struct FakeProject {
    pub root: PathBuf,
    pub sources: MemorySource,
    pub layer_ids: Arc<Vec<String>>,
    graph: MemoryGraph,
    reader: InMemoryGraph,
    search: MemorySearch,
    error: Mutex<Option<GraphError>>,
    on_close: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl FakeProject {
    /// Build an empty project without opening the root.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(), graph: MemoryGraph::default(), sources: MemorySource::default(),
            reader: InMemoryGraph::default(), search: MemorySearch::default(), error: Mutex::default(),
            layer_ids: Arc::default(), on_close: None,
        }
    }

    /// Seed graph, traversal and search from the same index batch.
    pub fn with_rows(root: impl Into<PathBuf>, rows: &StoreBatch<'_>) -> Result<Self, GraphError> {
        let mut project = Self::new(root);
        project.graph.write_batch(rows)?;
        let ids: Vec<_> = rows.nodes.iter().map(|n| n.id.as_str()).collect();
        let nodes = project.graph.nodes_by_ids(&ids)?;
        project.reader = InMemoryGraph::new(nodes.clone(), project.graph.edges_of_kind(&[])?, project.graph.all_files()?);
        project.search = MemorySearch(nodes);
        Ok(project)
    }

    /// Observe when the last handle releases this project.
    pub fn on_close(mut self, close: impl FnOnce() + Send + Sync + 'static) -> Self {
        self.on_close = Some(Box::new(close));
        self
    }
}

impl Drop for FakeProject {
    fn drop(&mut self) {
        if let Some(close) = self.on_close.take() {
            close();
        }
    }
}

impl graph_lookup::SymbolLookupHost for FakeProject {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> { self.reader.nodes_by_name(name) }

    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        self.search.search_nodes(query, &[], limit).unwrap().into_iter().map(|r| r.node).collect()
    }

    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        let generated: HashSet<_> = self.reader.all_files().into_iter()
            .filter(|f| f.generated == Some(true) && paths.contains(&f.path)).map(|f| f.path).collect();
        Box::new(move |path| generated.contains(path))
    }
}

use std::collections::HashSet;

impl ProjectHandle for FakeProject {
    fn root(&self) -> &Path { &self.root }
    fn graph(&self) -> &dyn graph_api::ProjectGraph { &self.graph }
    fn reader(&self) -> &dyn GraphReader { &self.reader }
    fn sources(&self) -> &dyn source_api::SourceAccess { &self.sources }
    fn search(&self) -> &dyn SearchRead { &self.search }
    fn layer_ids(&self) -> Result<Arc<Vec<String>>, String> { Ok(self.layer_ids.clone()) }
    fn db_path(&self) -> &Path { &self.root }
    fn has_base(&self) -> bool { !self.layer_ids.is_empty() }
    fn db_size_bytes(&self) -> u64 {
        0
    }

    fn wal_size_bytes(&self) -> u64 {
        0
    }

    fn completion(&self) -> Result<graph_api::IndexCompletion, GraphError> {
        Ok(IndexCompletion::Complete)
    }

    fn copied_in(&self) -> Result<bool, GraphError> { Ok(false) }
    fn stale_layer_states(&self) -> Option<(LayerId, Vec<LayerState>)> { None }

    fn take_error(&self) -> Option<GraphError> {
        self.error.lock().unwrap().take()
    }

    fn record_error(&self, error: GraphError) {
        self.error.lock().unwrap().get_or_insert(error);
    }

    fn snapshot(&self, read: &mut dyn FnMut()) -> Result<StateRead<()>, GraphError> {
        read();
        let state = LayerState {
            layer: self.graph.layer_id(), writes: self.graph.revision()?,
            recorded_revision: None, completion: IndexCompletion::Complete,
        };
        Ok(StateRead::Read { states: vec![state], value: () })
    }

    fn failed_references_with_full_name(&self, _: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError> {
        // Batches seed pending references only.
        Ok(Vec::new())
    }
}
