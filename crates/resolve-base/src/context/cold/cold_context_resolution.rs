use super::ColdContext;
use crate::context::ResolutionContext;
use crate::disk_paths::{is_known_path, source_entry_exists};
use ::shared::{DirState, FileSource, FileSourceError, Language, Node, NodeKind};
use std::path::PathBuf;
use std::sync::{atomic::Ordering, Arc, PoisonError};

impl ResolutionContext for ColdContext {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.nodes
            .nodes_in_file
            .get(file_path)
            .map(|s| s.to_vec())
            .unwrap_or_default()
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.nodes
            .nodes_by_name
            .get(name)
            .map(|s| s.to_vec())
            .unwrap_or_default()
    }

    fn shared_nodes_in_file(&self, file_path: &str) -> Arc<[Node]> {
        self.nodes
            .nodes_in_file
            .get(file_path)
            .cloned()
            .unwrap_or_default()
    }

    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.nodes
            .nodes_by_name
            .get(name)
            .cloned()
            .unwrap_or_default()
    }

    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        let lower = name.to_ascii_lowercase();
        self.nodes
            .nodes_by_lower_name
            .get(&lower)
            .cloned()
            .unwrap_or_default()
    }

    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        self.nodes
            .nodes_by_qualified_name
            .get(qualified_name)
            .map(|s| s.to_vec())
            .unwrap_or_default()
    }

    fn get_nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Vec<Node> {
        self.nodes
            .nodes_by_language_and_kind
            .get(&(language, kind))
            .map(|s| s.to_vec())
            .unwrap_or_default()
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.nodes.nodes_by_id.get(id).cloned()
    }

    fn files_importing(&self, file: &str) -> Vec<String> {
        self.cold_files_importing(file)
    }

    fn files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        self.cold_files_with_failed_imports(tails)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.files.all_files.clone()
    }

    fn has_cobol_module(&self) -> bool {
        self.nodes
            .nodes_by_language_and_kind
            .contains_key(&(Language::Cobol, NodeKind::Module))
    }

    fn indexed_files_by_stem(&self, member: &str) -> Vec<String> {
        self.files
            .files_by_stem
            .get(&member.to_lowercase())
            .cloned()
            .unwrap_or_default()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.files.indexed_files.contains(path)
    }

    fn file_source(&self) -> Option<&dyn FileSource> {
        Some(self.source.as_ref())
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.read_file_arc(path).map(|arc| arc.to_string())
    }

    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.cached_lines(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.indexed_or_on_disk(path)
    }
    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        if is_known_path(&self.files.indexed_files, path) {
            return Ok(true);
        }
        source_entry_exists(self.source.as_ref(), &self.root, path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.disk_is_directory(path)
    }
    fn dir_state(&self, path: &str) -> DirState {
        self.disk_dir_state(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.disk_list_directories(path)
    }
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        let guard = self
            .supertype_edges
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(edges) = guard.get(node_id) else {
            return Vec::new();
        };
        edges
            .iter()
            .filter_map(|e| self.nodes.nodes_by_id.get(&e.target).cloned())
            .collect()
    }

    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        let guard = self
            .unresolved_supertype_refs
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(entries) = guard.get(node_id) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries.iter().map(|(_, name)| name.clone()).collect();
        names.sort();
        names.dedup();
        names
    }

    fn supertype_generation(&self) -> u64 {
        self.supertype_generation.load(Ordering::Acquire)
    }

    fn project_root(&self) -> Option<PathBuf> {
        Some(self.root.clone())
    }
}
