//! A project built entirely from in-memory rows and sources.
pub mod session;
pub mod test_graph;
mod table;
pub use table::{open_fake_project, Table};

mod version;
mod rows;
mod observed;
pub use rows::{edge, node, record};
pub use observed::Observed;
use version::Version;
use graph_data::{GraphError, StoreBatch};
use graph_api::{LayerStamps, MetadataWrites};
use graph_memory::MemoryGraph;
use graph_reader::GraphReader;
use search_api::SearchRead;
use source_memory::MemorySource;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use tool_protocol::ProjectHandle;

/// A project with one initial snapshot and at most one published replacement.
pub struct FakeProject {
    pub root: PathBuf,
    pub sources: MemorySource,
    layer_ids: Option<Arc<Vec<String>>>,
    initial: Version,
    next: OnceLock<Version>,
    base: Option<Arc<MemoryGraph>>,
    error: Mutex<Option<GraphError>>,
    on_close: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl FakeProject {
    /// Build an empty project without opening the root.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(), sources: MemorySource::default(), error: Mutex::default(),
            initial: Version::default(), next: OnceLock::new(), base: None,
            layer_ids: None, on_close: None,
        }
    }

    /// Seed a completed first job without a search sidecar.
    pub fn with_rows(root: impl Into<PathBuf>, rows: &StoreBatch<'_>) -> Result<Self, GraphError> {
        Self::seeded(root, rows, 1, false)
    }

    /// Build every view from the same rows, including an unrecorded job when writes is zero.
    pub fn seeded(root: impl Into<PathBuf>, rows: &StoreBatch<'_>, writes: u64, sidecar: bool)
        -> Result<Self, GraphError>
    {
        let mut project = Self::new(root);
        project.initial = Version::build(rows, writes, sidecar)?;
        Ok(project)
    }

    fn version(&self) -> &Version {
        self.next.get().unwrap_or(&self.initial)
    }

    /// Configure search on the current snapshot without changing any rows.
    pub fn search_mut(&mut self) -> &mut search_memory::MemorySearch {
        &mut self.next.get_mut().unwrap_or(&mut self.initial).search
    }

    /// Publish graph, traversal and search together, preserving the sidecar and base.
    pub fn finish(&self, rows: &StoreBatch<'_>) -> bool {
        if self.next.get().is_some() { return false; }
        let writes = self.initial.graph.layer_stamps().unwrap()[0].1.writes;
        let mut version = Version::build(rows, writes + 1, self.initial.search.has_sidecar()).unwrap();
        if let Some(base) = &self.base { version.graph.pin_base(base.clone()); }
        self.next.set(version).is_ok()
    }

    /// Update only the in-memory source, leaving indexed rows and disk untouched.
    pub fn put(&mut self, relative: &str, bytes: impl AsRef<[u8]>) {
        self.sources.insert(self.root.join(relative), bytes.as_ref(), 2000);
    }

    /// Change the active build metadata without replacing rows.
    pub fn stamp(&self, name: &str, value: &str) {
        self.version().graph.set_metadata(name, value, 1000).unwrap();
    }

    /// Treat the seeded rows as a merged view, even if no file differs from the base.
    pub fn over_base(mut self, base: Arc<MemoryGraph>, changed_ids: Vec<String>) -> Self {
        self.layer_ids = Some(Arc::new(changed_ids));
        self.initial.graph.pin_base(base.clone());
        if let Some(next) = self.next.get_mut() { next.graph.pin_base(base.clone()); }
        self.base = Some(base);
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
        let mut indexed: std::collections::BTreeMap<_, _> = self.graph().file_hashes().ok()?.into_iter().collect();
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

    fn graph(&self) -> &dyn graph_api::ProjectGraph { &self.version().graph }
    fn reader(&self) -> &dyn GraphReader { &self.version().reader }
    fn sources(&self) -> &dyn source_api::SourceAccess { &self.sources }
    fn search(&self) -> &dyn SearchRead { &self.version().search }
    fn layer_ids(&self) -> Result<Arc<Vec<String>>, String> { Ok(self.layer_ids.clone().unwrap_or_default()) }
    fn has_base(&self) -> bool { self.layer_ids.is_some() }

    fn take_error(&self) -> Option<GraphError> {
        self.error.lock().unwrap().take()
    }

    fn record_error(&self, error: GraphError) {
        self.error.lock().unwrap().get_or_insert(error);
    }
}
