//! `MemoryContext`: a `ResolutionContext` over an in-memory graph and in-memory files.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use ::shared_model::Node;
use std::sync::atomic::Ordering;

/// The in-memory implementation of `ResolutionContext`, for resolver tests. Build it
/// with `add_node`, `add_file` and `add_disk_file`; record resolved supertype edges and unresolved supertype names
/// with `record_supertype` and `record_unresolved_supertype` (they take `&self`, so a resolver can hold the context). Directories are implied by file paths. It does not invent file
/// nodes: add a `NodeKind::File` node where one is wanted. Its supertype generation starts at 0 and goes up by one at
/// each record call; `add_node` does not change it, though a new node can change a supertype answer (an edge to an id
/// not yet added comes back once it is): add every node before a resolver reads the context.
#[derive(Debug, Default)]
pub struct MemoryContext {
    pub(super) root: Option<std::path::PathBuf>,
    pub(super) dirs: BTreeSet<String>,
    pub(super) confined: bool,
    pub(super) reads: Mutex<HashMap<String, usize>>,
    pub(super) nodes: Vec<Node>,
    pub(super) by_id: HashMap<String, usize>,
    pub(super) by_name: HashMap<String, Vec<usize>>,
    pub(super) by_qualified_name: HashMap<String, Vec<usize>>,
    pub(super) by_file: HashMap<String, Vec<usize>>,
    pub(super) indexed: BTreeSet<String>,
    pub(super) disk: BTreeMap<String, String>,
    pub(super) supertype_ids: Mutex<HashMap<String, Vec<String>>>,
    pub(super) unresolved_supertypes: Mutex<HashMap<String, Vec<String>>>,
    pub(super) supertype_generation: AtomicU64,
}

impl MemoryContext {
    /// Adds a file that is on disk but not indexed (`node_modules/...`, build output).
    pub fn add_disk_file(&mut self, path: &str, content: &str) {
        self.disk.insert(path.to_string(), content.to_string());
    }
}

impl MemoryContext {
    /// Adds a file that is both indexed and on disk.
    pub fn add_file(&mut self, path: &str, content: &str) {
        self.indexed.insert(path.to_string());
        self.disk.insert(path.to_string(), content.to_string());
    }
}

impl MemoryContext {
    /// Adds a node. Lookups return nodes in the order they were added. A second node with the same id replaces the
    /// id's entry for `get_node_by_id` but both stay in the name and file lookups.
    pub fn add_node(&mut self, node: Node) {
        let index = self.nodes.len();
        self.by_id.insert(node.id.clone(), index);
        self.by_name
            .entry(node.name.clone())
            .or_default()
            .push(index);
        self.by_qualified_name
            .entry(node.qualified_name.clone())
            .or_default()
            .push(index);
        self.by_file
            .entry(node.file_path.clone())
            .or_default()
            .push(index);
        self.nodes.push(node);
    }
}

impl MemoryContext {
    /// Records a resolved `extends` or `implements` edge from `from_id` to `target_id`, as the store does once the
    /// batch holding it is persisted, and advances the context's supertype generation by one.
    pub fn record_supertype(&self, from_id: &str, target_id: &str) {
        if let Ok(mut edges) = self.supertype_ids.lock() {
            edges
                .entry(from_id.to_string())
                .or_default()
                .push(target_id.to_string());
        }
        self.supertype_generation.fetch_add(1, Ordering::Relaxed);
    }
}

impl MemoryContext {
    /// Records an `extends` or `implements` reference of `from_id` that resolved to nothing, and advances the
    /// context's supertype generation by one.
    pub fn record_unresolved_supertype(&self, from_id: &str, name: &str) {
        if let Ok(mut names) = self.unresolved_supertypes.lock() {
            names
                .entry(from_id.to_string())
                .or_default()
                .push(name.to_string());
        }
        self.supertype_generation.fetch_add(1, Ordering::Relaxed);
    }
}

impl MemoryContext {
    /// Set the project root without changing the catalog or how paths are checked.
    pub fn with_root(mut self, root: &str) -> Self {
        self.root = Some(root.into());
        self
    }

    /// Make an explicit disk fixture. Outside files can be read but fail existence checks.
    pub fn rooted_disk(root: &str, files: &[(&str, String)], dirs: &[&str]) -> Self {
        let mut ctx = crate::disk_context(files).with_root(root);
        ctx.dirs.extend(dirs.iter().map(|dir| dir.to_string()));
        ctx.confined = true;
        ctx
    }

    /// Count file reads, including misses, so a test can observe cache reuse.
    pub fn reads(&self, path: &str) -> usize {
        self.reads.lock().unwrap().get(path).copied().unwrap_or(0)
    }
}
