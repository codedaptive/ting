use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::{ContextReads, StoreContext};
use crate::context::ResolutionContext;
use ::shared::DirState;
use ::shared::FileSource;
use ::shared::FileSourceError;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

impl<S: ContextReads> ResolutionContext for StoreContext<'_, S> {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.shared_nodes_in_file(file_path).to_vec()
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.shared_nodes_by_name(name).to_vec()
    }

    fn shared_nodes_in_file(&self, file_path: &str) -> Arc<[Node]> {
        self.stored_nodes_in_file(file_path)
    }

    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.stored_nodes_by_name(name)
    }

    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        self.stored_nodes_by_lower_name(name)
    }

    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        let read = || self.store.nodes_by_qualified_name(qualified_name);
        self.memoized("get_nodes_by_qualified_name", qualified_name, |m| &mut m.nodes_by_qualified_name, || {
            self.read("nodes_by_qualified_name", read)
        })
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.memoized("get_node_by_id", id, |m| &mut m.node_by_id, || {
            self.read("node_by_id", || self.store.node_by_id(id))
        })
    }

    fn files_importing(&self, file: &str) -> Vec<String> {
        self.stored_files_importing(file)
    }

    fn files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        self.stored_files_with_failed_imports(tails)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.stored_all_files()
    }

    fn get_nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Vec<Node> {
        self.method("get_nodes_by_language_and_kind", || {
            self.keep(self.read("nodes_by_language_and_kind", || {
                ::store::NodeReads::nodes_by_language_and_kind(self.store, language, kind)
            }))
        })
    }

    fn has_cobol_module(&self) -> bool {
        self.cobol_module()
    }

    fn indexed_files_by_stem(&self, member: &str) -> Vec<String> {
        self.files_by_stem(member)
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.stored_file_indexed(path)
    }

    fn file_reads(&self) -> Option<&dyn crate::context::FileReads> {
        Some(self)
    }

    fn file_source(&self) -> Option<&dyn FileSource> {
        Some(self.source.as_ref())
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.disk_read_file(path)
    }

    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.disk_read_lines(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.memoized("file_exists", path, |m| &mut m.file_exists, || {
            Ok(self.indexed_or_on_disk(path) == Ok(true))
        })
    }

    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        self.indexed_or_on_disk(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.dir_state(path) == DirState::Dir
    }

    fn dir_state(&self, path: &str) -> DirState {
        self.disk_dir_state(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.disk_list_directories(path)
    }

    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.stored_supertype_nodes(node_id)
    }

    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.stored_supertype_names(node_id)
    }

    fn project_root(&self) -> Option<PathBuf> {
        Some(self.root.clone())
    }

    fn supertype_generation(&self) -> u64 {
        self.supertype_generation.load(Ordering::Relaxed)
    }
}
