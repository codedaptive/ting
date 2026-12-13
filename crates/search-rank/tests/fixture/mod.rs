use ::shared::test_support::TempDir;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::DATABASE_FILENAME;

use ::store::Store;
use ::store::StoreBatch;
use search_reader::SearchReader;
use search_writer::SearchWriter;

/// A Rust function node `id` named `name` in `file`, qualified `file::name`, with no docstring or signature.
pub(super) fn node(id: &str, name: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Rust,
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

/// `node` with another kind.
pub(super) fn of_kind(kind: NodeKind, node: Node) -> Node {
    Node { kind, ..node }
}

/// The ids of `items`, in order.
pub(super) fn ids<T>(items: &[T], id: impl Fn(&T) -> &str) -> Vec<String> {
    items.iter().map(|item| id(item).to_string()).collect()
}

/// A real index holding some nodes, open for reading, and its search sidecar's writer and reader.
pub(super) struct RankIndex {
    pub(super) store: Store,
    pub(super) writer: SearchWriter,
    pub(super) reader: Option<SearchReader>,
    pub(super) dir: TempDir,
}

impl RankIndex {
    /// Write `nodes` in list order (so their row order is the list's), one batch per run of nodes in one file;
    /// rebuild the sidecar from them when `sidecar`, and open the readers.
    pub(super) fn new(label: &str, nodes: &[Node], sidecar: bool) -> RankIndex {
        let dir = TempDir::new(&format!("rank-{label}"));
        let path = dir.join(DATABASE_FILENAME);
        let store = Store::open_writer(&path).expect("open the writer");
        for run in nodes.chunk_by(|a, b| a.file_path == b.file_path) {
            write(&store, run);
        }
        store.close().expect("close the writer");
        let mut writer = SearchWriter::open(&path).expect("open the sidecar writer");
        if sidecar {
            writer.rebuild(nodes).expect("rebuild the sidecar");
        }
        let reader = SearchReader::open(&path).expect("open the sidecar");
        let store = Store::open_reader(&path).expect("open the reader");
        RankIndex {
            store,
            writer,
            reader,
            dir,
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
    store.write_batch(&batch).expect("write the rows");
}
