use std::path::PathBuf;
use std::sync::Arc;

use super::config_before_context::ConfigBeforeContext;
use ::resolve_base::context::{FileReads, ResolutionContext};
use ::shared::{Language, Node, NodeKind};

impl ResolutionContext for ConfigBeforeContext<'_> {
    fn read_file(&self, path: &str) -> Option<String> {
        if !self.changed.contains(path) {
            return self.after.read_file(path);
        }
        self.vcs?.file_at_revision(self.root, &self.revision, path).ok().flatten()
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        let mut names = self.after.list_directories(path);
        names.extend_from_slice(self.revision_children(path));
        names.sort();
        names.dedup();
        names
    }

    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.after.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.after.get_nodes_by_name(name)
    }

    fn shared_nodes_in_file(&self, path: &str) -> Arc<[Node]> {
        self.after.shared_nodes_in_file(path)
    }

    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.after.shared_nodes_by_name(name)
    }

    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        self.after.shared_nodes_by_lower_name(name)
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.after.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.after.get_node_by_id(id)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.after.get_all_files()
    }

    fn get_nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Vec<Node> {
        self.after.get_nodes_by_language_and_kind(language, kind)
    }

    fn has_cobol_module(&self) -> bool {
        self.after.has_cobol_module()
    }

    fn indexed_files_by_stem(&self, member: &str) -> Vec<String> {
        self.after.indexed_files_by_stem(member)
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.after.is_indexed_file(path)
    }

    fn file_reads(&self) -> Option<&dyn FileReads> {
        self.after.file_reads()
    }

    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.after.read_lines(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.after.file_exists(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.after.is_directory(path)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.after.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.after.get_unresolved_supertype_names(id)
    }

    fn supertype_generation(&self) -> u64 {
        self.after.supertype_generation()
    }

    fn project_root(&self) -> Option<PathBuf> {
        self.after.project_root()
    }
}
