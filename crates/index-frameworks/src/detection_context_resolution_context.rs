//! Framework detection's filesystem reads and empty graph queries.

use std::path::{Component, Path, PathBuf};

use crate::detection_context::DetectionContext;
use ::source_files_limits::read_bounded_source;
use ::resolve_base_model::context::ResolutionContext;
use shared_model::Node;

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

    // The fork's detection read also returns None for files (including manifests) over the size limit:
    // `4fdda779`, src/extraction/index.ts:2261-2263, #1910. Decode bounded bytes lossily like Node's UTF-8 read.
    fn read_file(&self, path: &str) -> Option<String> {
        Some(String::from_utf8_lossy(&read_bounded_source(&probe(self, path)?).ok()?.bytes?).into_owned())
    }

    // A directory counts too: the fork's detection probe stats the path, so a directory is found too (`4fdda779`, src/extraction/index.ts:2252-2255).
    // contained_path resolves symlinks first, so an in-root link to an entry outside the root does not count.
    fn file_exists(&self, path: &str) -> bool {
        probe(self, path).is_some_and(|path| path.is_file() || path.is_dir())
    }

    fn is_directory(&self, path: &str) -> bool {
        probe(self, path).is_some_and(|path| path.is_dir())
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        let Some(path) = probe(self, path) else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir(path) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        // ResolutionContext requires sorted names; the fork returns readdir order.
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

/// Records `path` among `context`'s probed paths, then resolves it inside the root (`contained_path`).
fn probe(context: &DetectionContext<'_>, path: &str) -> Option<PathBuf> {
    context.probed.borrow_mut().insert(path.to_string());
    contained_path(context.root, path)
}

/// Reject lexical escapes and resolve symlinks before a detector touches disk, matching the fork's
/// `validatePathWithinRoot` probe (`4fdda779`, `src/extraction/index.ts`:2232-2233).
fn contained_path(root: &Path, path: &str) -> Option<PathBuf> {
    if Path::new(path).components().any(|part| matches!(part, Component::ParentDir | Component::RootDir | Component::Prefix(_))) {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let target = root.join(path).canonicalize().ok()?;
    target.starts_with(root).then_some(target)
}
