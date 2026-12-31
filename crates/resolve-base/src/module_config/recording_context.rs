use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use ::shared::{FileSource, FileSourceError, Node};

use super::recording_source::RecordingSource;
use crate::context::ResolutionContext;

pub(super) struct RecordingContext<'a> {
    pub(super) inner: &'a dyn ResolutionContext,
    pub(super) read: Arc<Mutex<BTreeSet<String>>>,
    pub(super) source: Option<RecordingSource<'a>>,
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

    fn files_importing(&self, file: &str) -> Vec<String> {
        self.inner.files_importing(file)
    }

    fn files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        self.inner.files_with_failed_imports(tails)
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

    fn file_source(&self) -> Option<&dyn FileSource> {
        self.source.as_ref().map(|source| source as &dyn FileSource)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        let text = self.inner.read_file(path)?;
        self.read.lock().unwrap_or_else(PoisonError::into_inner).insert(path.to_string());
        Some(text)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
    }

    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        self.inner.try_file_exists(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.inner.is_directory(path)
    }

    fn dir_state(&self, path: &str) -> ::shared::DirState {
        self.inner.dir_state(path)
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
