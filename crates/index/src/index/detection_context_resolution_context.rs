use std::path::{Component, Path, PathBuf};

use super::DetectionContext;
use ::source_files::read_bounded_source_with;
use ::resolve_base::context::ResolutionContext;
use ::shared::{DirState, EntryKind, FileSource, Node};

impl ResolutionContext for DetectionContext<'_> {
    fn get_nodes_in_file(&self, _file_path: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_nodes_by_name(&self, _name: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_nodes_by_qualified_name(&self, _qualified_name: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_node_by_id(&self, _id: &str) -> Option<Node> {
        None
    }

    fn get_all_files(&self) -> Vec<String> {
        self.files.to_vec()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.files.iter().any(|file| file == path)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        let bytes = read_bounded_source_with(self.source, &probe(self, path)?).ok()?.bytes?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn file_exists(&self, path: &str) -> bool {
        probe(self, path)
            .and_then(|path| self.source.metadata(&path).ok())
            .is_some_and(|metadata| matches!(metadata.kind, EntryKind::File | EntryKind::Directory))
    }

    fn is_directory(&self, path: &str) -> bool {
        probe(self, path).is_some_and(|path| self.source.is_dir(&path))
    }

    fn dir_state(&self, path: &str) -> DirState {
        probe(self, path).map_or(DirState::NotDir, |path| self.source.dir_state(&path))
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        let Some(listing) = probe(self, path).and_then(|path| self.source.list_directory(&path).ok()) else {
            return Vec::new();
        };
        let mut names: Vec<String> = listing
            .entries
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Directory)
            .map(|entry| entry.name)
            .collect();
        names.sort();
        names
    }

    fn get_supertype_nodes(&self, _node_id: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_unresolved_supertype_names(&self, _node_id: &str) -> Vec<String> {
        Vec::new()
    }
}

fn probe(context: &DetectionContext<'_>, path: &str) -> Option<PathBuf> {
    context.probed.borrow_mut().insert(path.to_string());
    contained_path(context.source, context.root, path)
}

fn contained_path(source: &dyn FileSource, root: &Path, path: &str) -> Option<PathBuf> {
    if Path::new(path).components().any(|part| matches!(part, Component::ParentDir | Component::RootDir | Component::Prefix(_))) {
        return None;
    }
    let target = source.canonicalize(&root.join(path)).ok()?;
    target.starts_with(source.canonicalize(root).ok()?).then_some(target)
}
