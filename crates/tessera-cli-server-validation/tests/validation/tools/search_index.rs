//! `SearchIndex`: a real index and its search sidecar in a temp folder, searched through `search_nodes`.

use ::shared::test_support::TempDir;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::store_handle::Store;
use ::graph_data::StoreBatch;
use ::search_reader::SearchReader;
use ::search_writer::SearchWriter;
use ::search_catalog::NodeCatalog;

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
    _dir: TempDir,
    pub store: Store,
    _writer: SearchWriter,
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
            _writer: search_writer,
            catalog: NodeCatalog::default(),
            _dir: dir,
        }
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
