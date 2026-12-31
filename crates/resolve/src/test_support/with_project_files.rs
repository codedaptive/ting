use std::path::PathBuf;

use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{read_text, FileSource, Node};

struct Project {
    graph: MemoryContext,
    root: PathBuf,
    source: MemoryFileSource,
}

pub(crate) fn with_project_files(
    fixture: FileSourceFixture,
    check: impl FnOnce(&dyn ResolutionContext),
) {
    let root = PathBuf::from("/resolve-memory-project");
    check(&Project {
        graph: MemoryContext::default(),
        source: MemoryFileSource::from_fixture(&root, &fixture, None, false),
        root,
    });
}

impl ResolutionContext for Project {
    fn file_source(&self) -> Option<&dyn FileSource> {
        Some(&self.source)
    }

    fn project_root(&self) -> Option<PathBuf> {
        Some(self.root.clone())
    }

    fn read_file(&self, path: &str) -> Option<String> {
        read_text(&self.source, &self.root.join(path), u64::MAX)
    }

    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.graph.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.graph.get_nodes_by_name(name)
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.graph.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.graph.get_node_by_id(id)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.graph.get_all_files()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.graph.is_indexed_file(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.source.exists(&self.root.join(path))
    }

    fn is_directory(&self, path: &str) -> bool {
        self.source.is_dir(&self.root.join(path))
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.graph.list_directories(path)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.graph.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.graph.get_unresolved_supertype_names(id)
    }
}
