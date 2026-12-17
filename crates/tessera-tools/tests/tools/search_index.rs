//! `SearchIndex`: a real index and its search sidecar in a temp folder, searched through `search_nodes`.

use std::path::PathBuf;

use ::shared::test_support::TempDir;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::store_handle::Store;
use ::graph_data::StoreBatch;
use super::{NodeCatalog, SearchOptions, SearchReader, SearchResult, SearchWriter, search_nodes};

/// A node of `kind` named `name` in `file`, qualified `qualified`, with the fields search does not read filled in.
pub fn sym(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: file.into(),
        language: Language::Typescript,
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
        updated_at: 1,
    }
}

/// An index holding some nodes, its sidecar's writer and reader, and the catalog the searches keep.
pub struct SearchIndex {
    pub dir: TempDir,
    pub store: Store,
    pub writer: SearchWriter,
    pub reader: Option<SearchReader>,
    pub catalog: NodeCatalog,
}

impl SearchIndex {
    /// Write `nodes` (row order is list order; one batch per run of one file's nodes), then rebuild the sidecar from
    /// them when `sidecar` (else the sidecar has no corpus and the search runs as the fork without FTS5).
    pub fn new(label: &str, nodes: &[Node], sidecar: bool) -> SearchIndex {
        let dir = TempDir::new(label);
        let path = dir.join(::store_location::DATABASE_FILENAME);
        let writer = Store::open_writer(&path).expect("open the writer");
        for run in nodes.chunk_by(|a, b| a.file_path == b.file_path) {
            write(&writer, run);
        }
        writer.close().expect("close the writer");
        let mut search_writer = SearchWriter::open(&path).expect("open the sidecar writer");
        if sidecar {
            search_writer.rebuild(nodes).expect("rebuild the sidecar");
        }
        SearchIndex {
            reader: SearchReader::open(&path).expect("open the sidecar"),
            store: Store::open_reader(&path).expect("open the reader"),
            writer: search_writer,
            catalog: NodeCatalog::default(),
            dir,
        }
    }

    /// The index file.
    pub fn db(&self) -> PathBuf {
        self.dir.join(::store_location::DATABASE_FILENAME)
    }

    /// `search_nodes` with `options`.
    pub fn search(&mut self, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
        search_nodes(
            &self.store,
            &self.store,
            &mut self.catalog,
            &mut self.reader,
            query,
            options,
        )
        .expect("search")
    }

    /// The names `search_nodes` returns at `limit` and `offset`.
    pub fn names(&mut self, query: &str, limit: usize, offset: usize) -> Vec<String> {
        let options = SearchOptions {
            limit,
            offset,
            ..SearchOptions::default()
        };
        self.search(query, &options)
            .into_iter()
            .map(|r| r.node.name)
            .collect()
    }

    /// Replace the nodes of the file `path` with `nodes` in the store, then in the sidecar, as a sync does.
    pub fn replace_file(&mut self, path: &str, nodes: &[Node]) {
        let writer = Store::open_writer(&self.db()).expect("open the writer");
        writer
            .delete_file_rows(path)
            .expect("delete the file's rows");
        write(&writer, nodes);
        writer.close().expect("close the writer");
        self.writer.begin().expect("begin");
        self.writer.replace_file(path, nodes).expect("replace_file");
        self.writer.commit().expect("commit");
    }
}

fn write(store: &Store, nodes: &[Node]) {
    let batch = StoreBatch {
        nodes,
        edges: &[],
        references: &[],
        files: &[],
    };
    store.write_batch(&batch).expect("write a file's rows");
}
