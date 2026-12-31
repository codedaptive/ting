//! `TestProject`: a project root in a fresh temp folder with an index written through the store's writer as one
//! finished index job (write count 1, no incomplete mark), and, when asked, a search sidecar. Test-only; the
//! handlers' unit tests use it too.

use std::path::Path;

use ::shared::test_support::TempDir;
use ::shared::{Edge, EdgeKind, ReferenceKind, UnresolvedReference};
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::database_path;
use ::store::Store;
use ::store::StoreBatch;
use ::search::search::corpus::SearchWriter;

use super::indexed_project::IndexedProject;

/// A project root holding an index. Dropping it removes the folder.
pub struct TestProject {
    pub(crate) dir: TempDir,
}

impl TestProject {
    /// Write `files` and, for each, one `file` node and `symbols - 1` function nodes (so a file's record and its
    /// nodes agree), all in one finished index job; with `sidecar`, rebuild a search sidecar from those
    /// nodes. `label` names the test in the folder name.
    pub fn new(label: &str, files: &[(&str, Language, u32)], sidecar: bool) -> TestProject {
        let records: Vec<FileRecord> = files
            .iter()
            .map(|&(path, language, n)| file_record(path, language, n))
            .collect();
        let nodes: Vec<Node> = files
            .iter()
            .flat_map(|&(path, language, n)| {
                (0..n).map(move |i| {
                    let kind = if i == 0 {
                        NodeKind::File
                    } else {
                        NodeKind::Function
                    };
                    node(&format!("{path}#{i}"), kind, path, language)
                })
            })
            .collect();
        TestProject::with_rows(label, &nodes, &[], &records, sidecar)
    }

    pub fn with_rows(
        label: &str,
        nodes: &[Node],
        edges: &[Edge],
        files: &[FileRecord],
        sidecar: bool,
    ) -> TestProject {
        let dir = TempDir::new(&format!("project-{label}"));
        let db = database_path(&dir.path);
        let writer = Store::open_writer(&db).expect("open the writer");
        let batch = StoreBatch {
            nodes,
            edges,
            references: &[],
            files,
        };
        writer
            .finish_index_job(&batch, &[], 1_000)
            .expect("write the rows as a finished job");
        writer.fill_search_counts().expect("fill search counts");
        writer.close().expect("close the writer");
        if sidecar {
            let mut search = SearchWriter::open(&db).expect("open the sidecar");
            search.rebuild(nodes).expect("rebuild the sidecar");
            let revision = Store::open_reader(&db).unwrap().content_revision().unwrap();
            search.stamp_content_revision(revision).unwrap();
        }
        TestProject { dir }
    }

    pub fn leave_unfinished(&self, pending: usize) {
        let writer = Store::open_writer(&database_path(self.root())).unwrap();
        let reference = UnresolvedReference {
            from_node_id: "pending-source".into(),
            reference_name: "missing".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1,
            column: 1,
            file_path: Some("src/lib.rs".into()),
            language: None,
            candidates: None,
            row_id: None,
        };
        writer.write_batch(&StoreBatch {
            references: &vec![reference; pending],
            ..StoreBatch::default()
        }).unwrap();
        writer.begin_index_job(1_000).unwrap();
        writer.close().unwrap();
    }

    /// The project root.
    pub fn root(&self) -> &Path {
        &self.dir.path
    }

    /// The project, opened.
    pub fn open(&self) -> IndexedProject {
        IndexedProject::open(self.root()).expect("open the project")
    }

    pub fn sparse_checkout(&self, files: &[(&str, &str)], cone: &str) {
        for (path, content) in files {
            let file = self.root().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, content).unwrap();
        }
        self.git(&["init", "-q"]);
        let mut add = vec!["add"];
        add.extend(files.iter().map(|(path, _)| *path));
        self.git(&add);
        self.git(&["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"]);
        self.git(&["sparse-checkout", "set", cone]);
    }

    pub fn git(&self, args: &[&str]) {
        let output = std::process::Command::new("git")
            .current_dir(self.root())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
}

/// The record of a file indexed at time 1,000 with `node_count` symbols.
pub fn file_record(path: &str, language: Language, node_count: u32) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("h-{path}"),
        language,
        size: 100,
        modified_at: 1_000,
        indexed_at: 1_000,
        node_count,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

/// A node named and qualified by its id, at lines 1-2.
pub fn node(id: &str, kind: NodeKind, path: &str, language: Language) -> Node {
    Node {
        id: id.into(),
        kind,
        name: id.into(),
        qualified_name: id.into(),
        file_path: path.into(),
        language,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}
