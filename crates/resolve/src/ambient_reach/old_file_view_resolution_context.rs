use super::old_file_view::OldFileView;
use ::resolve_base::context::ResolutionContext;
use ::shared::{FileSourceError, Language, Node, NodeKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl ResolutionContext for OldFileView<'_> {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        if path == self.path { self.before.to_vec() } else { self.inner.get_nodes_in_file(path) }
    }

    fn shared_nodes_in_file(&self, path: &str) -> Arc<[Node]> {
        if path == self.path { self.before.into() } else { self.inner.shared_nodes_in_file(path) }
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.replace_nodes(self.inner.get_nodes_by_name(name), |n| n.name == name)
    }

    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.replace_nodes(self.inner.shared_nodes_by_name(name).to_vec(), |n| n.name == name).into()
    }

    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        self.replace_nodes(self.inner.shared_nodes_by_lower_name(name).to_vec(), |n| {
            n.name.eq_ignore_ascii_case(name)
        }).into()
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.replace_nodes(self.inner.get_nodes_by_qualified_name(name), |n| n.qualified_name == name)
    }

    fn get_nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Vec<Node> {
        self.replace_nodes(self.inner.get_nodes_by_language_and_kind(language, kind), |n| {
            n.language == language && n.kind == kind
        })
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.before.iter().find(|n| n.id == id).cloned().or_else(|| {
            self.inner.get_node_by_id(id).filter(|n| n.file_path != self.path)
        })
    }

    fn files_importing(&self, file: &str) -> Vec<String> {
        self.inner.files_importing(file)
    }

    fn files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        self.inner.files_with_failed_imports(tails)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.replace_path(self.inner.get_all_files(), true)
    }

    fn indexed_files_by_stem(&self, member: &str) -> Vec<String> {
        let matches = Path::new(&self.path.replace('\\', "/"))
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.to_lowercase() == member.to_lowercase());
        self.replace_path(self.inner.indexed_files_by_stem(member), matches)
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        if path == self.path { self.has_old_state() } else { self.inner.is_indexed_file(path) }
    }

    fn file_source(&self) -> Option<&dyn ::shared::FileSource> {
        self.inner.file_source()
    }

    fn read_file(&self, path: &str) -> Option<String> {
        if path == self.path { self.text.map(str::to_owned) } else { self.inner.read_file(path) }
    }

    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        if path != self.path {
            return self.inner.read_lines(path);
        }
        self.text.map(|text| {
            text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned()).collect()
        })
    }

    fn file_exists(&self, path: &str) -> bool {
        if path == self.path { self.has_old_state() } else { self.inner.file_exists(path) }
    }

    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        if path == self.path { Ok(self.has_old_state()) } else { self.inner.try_file_exists(path) }
    }

    fn has_cobol_module(&self) -> bool {
        self.inner.has_cobol_module()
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

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(id)
    }

    fn supertype_generation(&self) -> u64 {
        self.inner.supertype_generation()
    }

    fn project_root(&self) -> Option<PathBuf> {
        self.inner.project_root()
    }
}
