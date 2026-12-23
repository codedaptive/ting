use std::path::PathBuf;
use std::sync::Arc;

use ::resolve_base::context::{FileReads, ResolutionContext};
use ::shared::Node;

pub(crate) struct ScopedResolutionContext<'a> {
    pub(super) inner: &'a dyn ResolutionContext,
    pub(super) files: Vec<String>,
}

impl ResolutionContext for ScopedResolutionContext<'_> {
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

    fn get_all_files(&self) -> Vec<String> {
        self.files.clone()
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

    fn file_source(&self) -> Option<&dyn ::shared::FileSource> {
        self.inner.file_source()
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

    fn supertype_generation(&self) -> u64 {
        self.inner.supertype_generation()
    }

    fn project_root(&self) -> Option<PathBuf> {
        self.inner.project_root()
    }
}

#[cfg(test)]
mod fixture {
    use super::*;
    use ::resolve_base::context::MemoryContext;
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use ::shared::{read_text, FileSource};

    struct Project {
        graph: MemoryContext,
        root: PathBuf,
        source: MemoryFileSource,
    }

    impl ScopedResolutionContext<'_> {
        pub(crate) fn with_project_files(fixture: FileSourceFixture, check: impl FnOnce(&dyn ResolutionContext)) {
            let root = PathBuf::from("/resolve-memory-project");
            let project = Project {
                graph: MemoryContext::default(),
                source: MemoryFileSource::from_fixture(&root, &fixture, None, false),
                root,
            };
            check(&ScopedResolutionContext { inner: &project, files: Vec::new() });
        }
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
}
