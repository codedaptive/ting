//! `RecordingContext`: a context that notes each file read through it.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use ::shared_model::Node;

use resolve_base_model::context::ResolutionContext;

/// Answers each call it implements from `inner`, the lowered-name read, `has_cobol_module` and
/// `indexed_files_by_stem` included; `shared_nodes_by_name`,
/// `shared_nodes_in_file`, `read_lines` and `supertype_generation` keep the trait defaults, which build on the calls
/// it forwards (`supertype_generation` is 0). Records in `read` each path whose `read_file` returned text. Run through
/// `load_project_aliases`, it collects the config files that loading reads, its `extends` chain included, as the fork
/// fills `moduleConfigFiles` through `loadProjectAliases(root, read)` (fork 4fdda779
/// src/resolution/path-aliases.ts:198, :283).
pub(super) struct RecordingContext<'a> {
    pub(super) inner: &'a dyn ResolutionContext,
    pub(super) read: RefCell<BTreeSet<String>>,
}

impl ResolutionContext for RecordingContext<'_> {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(file_path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }

    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        self.inner.shared_nodes_by_lower_name(name)
    }

    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_qualified_name(qualified_name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.get_node_by_id(id)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.inner.get_all_files()
    }

    fn has_cobol_module(&self) -> bool {
        self.inner.has_cobol_module()
    }

    fn indexed_files_by_stem(&self, member: &str) -> Vec<String> {
        self.inner.indexed_files_by_stem(member)
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.inner.is_indexed_file(path)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        let text = self.inner.read_file(path)?;
        self.read.borrow_mut().insert(path.to_string());
        Some(text)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.inner.is_directory(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.inner.list_directories(path)
    }

    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(node_id)
    }

    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(node_id)
    }

    fn project_root(&self) -> Option<PathBuf> {
        self.inner.project_root()
    }
}
