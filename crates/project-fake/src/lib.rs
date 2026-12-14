//! A project built entirely from in-memory rows and sources.
pub mod session;
pub mod test_graph;
mod table;
pub use table::{open_fake_project, Table};

use graph_api::{EdgeReads, FileReads, NodeReads, FileWrites, GraphError, MetadataWrites, StoreBatch};
use graph_memory::MemoryGraph;
use graph_reader::GraphReader;
use graph_memory::InMemoryGraph;
use search_api::SearchRead;
use search_memory::MemorySearch;
use source_memory::MemorySource;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tool_protocol::ProjectHandle;

/// One independent read-only fixture.
pub struct FakeProject {
    pub root: PathBuf,
    pub sources: MemorySource,
    layer_ids: Option<Arc<Vec<String>>>,
    graph: MemoryGraph,
    reader: InMemoryGraph,
    pub search: MemorySearch,
    error: Mutex<Option<GraphError>>,
    on_close: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl FakeProject {
    /// Build an empty project without opening the root.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(), graph: MemoryGraph::default(), sources: MemorySource::default(),
            reader: InMemoryGraph::default(), search: MemorySearch::default(), error: Mutex::default(),
            layer_ids: None, on_close: None,
        }
    }

    /// Seed graph, traversal and search from the same index batch.
    pub fn with_rows(root: impl Into<PathBuf>, rows: &StoreBatch<'_>) -> Result<Self, GraphError> {
        let mut project = Self::new(root);
        project.graph.write_batch(rows)?;
        let ids: Vec<_> = rows.nodes.iter().map(|n| n.id.as_str()).collect();
        let nodes = project.graph.nodes_by_ids(&ids)?;
        project.reader = InMemoryGraph::new(nodes.clone(), project.graph.edges_of_kind(&[])?, project.graph.all_files()?);
        project.search = MemorySearch::new(nodes);
        project.graph.set_metadata(graph_data::status::WRITE_COUNT_KEY, "1", 1000)?;
        project.graph.checkpoint();
        Ok(project)
    }

    /// Treat the seeded rows as a merged view, even if no file differs from the base.
    pub fn over_base(mut self, changed_ids: Vec<String>) -> Self {
        self.layer_ids = Some(Arc::new(changed_ids));
        self.graph.pin_base(Arc::new(MemoryGraph::default()));
        self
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

impl ProjectHandle for FakeProject {
    fn root(&self) -> &Path { &self.root }
    fn vcs(&self) -> Box<dyn ccvcslib::Vcs> {
        Box::new(vcs_fake::Repository::default())
    }

    fn count_changes(&self) -> Option<usize> {
        let mut indexed: std::collections::BTreeMap<_, _> = self.graph.file_hashes().ok()?.into_iter().collect();
        let config = self.sources().load_scan_config(&self.root);
        let mut changed = 0;
        for path in self.sources().scan_directory(&self.root, &config) {
            let source = self.sources().read_bounded_source(&self.root.join(&path)).ok()?;
            if let Some(text) = source_model::indexed_text(&path, &source) {
                let hash = source_model::hash_content(&text);
                changed += usize::from(indexed.remove(&path).as_ref() != Some(&hash));
            }
        }
        Some(changed + indexed.len())
    }

    fn graph(&self) -> &dyn graph_api::ProjectGraph { &self.graph }
    fn reader(&self) -> &dyn GraphReader { &self.reader }
    fn sources(&self) -> &dyn source_api::SourceAccess { &self.sources }
    fn search(&self) -> &dyn SearchRead { &self.search }
    fn layer_ids(&self) -> Result<Arc<Vec<String>>, String> { Ok(self.layer_ids.clone().unwrap_or_default()) }
    fn has_base(&self) -> bool { self.layer_ids.is_some() }

    fn take_error(&self) -> Option<GraphError> {
        self.error.lock().unwrap().take()
    }

    fn record_error(&self, error: GraphError) {
        self.error.lock().unwrap().get_or_insert(error);
    }
}
