use std::cell::OnceCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ::resolve_base::context::{FileReads, ResolutionContext};
use ::shared::{DirState, FileSource, Language, Node, NodeKind};

use super::detection_probe_source::DetectionProbeSource;

pub(super) struct DetectionProbeContext<'a> {
    inner: &'a dyn ResolutionContext,
    unread: Arc<AtomicBool>,
    source: OnceCell<Option<DetectionProbeSource<'a>>>,
}

impl<'a> DetectionProbeContext<'a> {
    pub(super) fn new(inner: &'a dyn ResolutionContext) -> Self {
        Self {
            inner,
            unread: Arc::default(),
            source: OnceCell::new(),
        }
    }

    pub(super) fn unread(&self) -> bool {
        self.unread.load(Ordering::Relaxed)
    }
}

impl ResolutionContext for DetectionProbeContext<'_> {
    fn dir_state(&self, path: &str) -> DirState {
        let state = self.inner.dir_state(path);
        self.unread
            .fetch_or(state == DirState::NotRead, Ordering::Relaxed);
        state
    }

    fn is_directory(&self, path: &str) -> bool {
        self.dir_state(path) == DirState::Dir
    }

    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(file_path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }

    fn shared_nodes_in_file(&self, file_path: &str) -> Arc<[Node]> {
        self.inner.shared_nodes_in_file(file_path)
    }

    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.inner.shared_nodes_by_name(name)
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

    fn get_nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Vec<Node> {
        self.inner.get_nodes_by_language_and_kind(language, kind)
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

    fn file_reads(&self) -> Option<&dyn FileReads> {
        self.inner.file_reads()
    }

    fn file_source(&self) -> Option<&dyn FileSource> {
        self.source
            .get_or_init(|| {
                self.inner.file_source().map(|inner| DetectionProbeSource {
                    inner,
                    unread: Arc::clone(&self.unread),
                })
            })
            .as_ref()
            .map(|source| source as &dyn FileSource)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.inner.read_file(path)
    }

    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.inner.read_lines(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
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

    fn supertype_generation(&self) -> u64 {
        self.inner.supertype_generation()
    }

    fn project_root(&self) -> Option<PathBuf> {
        self.inner.project_root()
    }
}
