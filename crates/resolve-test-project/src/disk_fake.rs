//! In-memory disk fixture: existence stays inside the root, while reads may leave it.
//! Explicit directories count as existing; file paths also make their parent directories answer `is_directory`.

use std::collections::HashSet;
use std::path::PathBuf;

use ::shared_model::Node;

use resolve_base_model::context::{MemoryContext, ResolutionContext};
use resolve_base_paths::escapes_root;

/// A `ResolutionContext` over in-memory files and directories, their paths relative to `root`; a path that leaves
/// the root (`../`) can be read but never exists (`file_exists` false). Built with `DiskFake::new`.
pub struct DiskFake {
    /// Populate the indexed graph and disk before passing the fixture to a resolver.
    pub files: MemoryContext,
    pub(super) dirs: HashSet<String>,
    pub(super) root: PathBuf,
}

impl ResolutionContext for DiskFake {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.files.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.files.get_nodes_by_name(name)
    }

    fn shared_nodes_by_lower_name(&self, name: &str) -> std::sync::Arc<[Node]> {
        self.files.shared_nodes_by_lower_name(name)
    }

    fn supertype_generation(&self) -> u64 {
        self.files.supertype_generation()
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.files.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.files.get_node_by_id(id)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.files.get_all_files()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.files.is_indexed_file(path)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.files.read_file(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        !escapes_root(path) && (self.files.file_exists(path) || self.dirs.contains(path))
    }

    fn is_directory(&self, path: &str) -> bool {
        self.dirs.contains(path) || self.files.is_directory(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.files.list_directories(path)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.files.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.files.get_unresolved_supertype_names(id)
    }

    fn project_root(&self) -> Option<PathBuf> {
        Some(self.root.clone())
    }
}
