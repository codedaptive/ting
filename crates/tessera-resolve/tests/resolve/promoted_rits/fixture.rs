//! A real cold index for the promoted-feature integration tests: source-files discovers files, extract parses them, resolve
//! links their references, and index writes the result through store. No nodes or references are fabricated.

use std::path::PathBuf;

use ::index_build::index_repo;
use ::index_types::{IndexOptions, IndexResult};
use ::index_search::NoSearchSink;
use ::shared::test_support::TempDir;
use ::shared_model::{Edge, EdgeKind, Node, NodeKind};
use ::store_handle::Store;

pub(crate) struct Indexed {
    pub store: Store,
    pub root: PathBuf,
    pub result: IndexResult,
    _dir: TempDir,
}

impl Indexed {
    pub fn from_json(label: &str, fixture: &str) -> Self {
        let files: std::collections::BTreeMap<String, String> =
            serde_json::from_str(fixture).unwrap();
        let sources: Vec<_> = files
            .iter()
            .map(|(path, content)| (path.as_str(), content.as_str()))
            .collect();
        Self::new(label, &sources)
    }

    pub fn new(label: &str, files: &[(&str, &str)]) -> Self {
        let dir = TempDir::new(label);
        let root = dir.path.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        for (path, content) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        let store = Store::open_writer(&dir.path.join("index.db")).unwrap();
        let options = IndexOptions {
            threads: 1,
            indexed_at: Some(1_000),
            ..IndexOptions::default()
        };
        let result = index_repo(
            &root,
            &store,
            &options,
            &mut NoSearchSink,
            &mut |_| {},
            None,
        )
        .unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.files_errored, 0, "{result:?}");
        Self {
            store,
            root,
            result,
            _dir: dir,
        }
    }

    pub fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub fn named(&self, file: &str, name: &str) -> Node {
        let mut found: Vec<_> = self
            .store
            .nodes_by_file(file)
            .unwrap()
            .into_iter()
            .filter(|n| n.name == name && !matches!(n.kind, NodeKind::File | NodeKind::Import))
            .collect();
        assert_eq!(found.len(), 1, "one {name} in {file}: {found:?}");
        found.pop().unwrap()
    }

    pub fn edges(&self, file: &str, kind: EdgeKind) -> Vec<(Edge, Node)> {
        let nodes = self.store.nodes_by_file(file).unwrap();
        let ids: Vec<_> = nodes.iter().map(|n| n.id.as_str()).collect();
        self.store
            .edges_out_of(&ids, &[kind])
            .unwrap()
            .into_iter()
            .map(|edge| {
                let target = self
                    .store
                    .node_by_id(&edge.target)
                    .unwrap()
                    .expect("edge target exists");
                (edge, target)
            })
            .collect()
    }

    pub fn outgoing(&self, file: &str, source: &str, kind: EdgeKind) -> Vec<(Edge, Node)> {
        let source = self.named(file, source);
        self.store
            .edges_out(&source.id, &[kind])
            .unwrap()
            .into_iter()
            .map(|edge| {
                let target = self
                    .store
                    .node_by_id(&edge.target)
                    .unwrap()
                    .expect("edge target exists");
                (edge, target)
            })
            .collect()
    }

    pub fn module_imports(&self, file: &str, module: &str) -> Vec<(Edge, Node)> {
        self.edges(file, EdgeKind::Imports)
            .into_iter()
            .filter(|(edge, _)| {
                edge.metadata
                    .as_ref()
                    .and_then(|meta| meta.get("refName"))
                    .and_then(|name| name.as_str())
                    == Some(module)
            })
            .map(|(edge, target)| {
                assert_eq!(
                    target.kind,
                    NodeKind::File,
                    "Python module import {module} targets a file"
                );
                (edge, target)
            })
            .collect()
    }
}
