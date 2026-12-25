//! Fixtures for the rank unit tests: catalog rows and nodes with the fields search does not read filled in, a
//! catalog built from rows, and a real index with its search sidecar in a temp folder. Test-only.

use ::shared::test_support::TempDir;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::DATABASE_FILENAME;
use ::store::CatalogNode;
use ::store::Store;
use ::store::StoreBatch;
use crate::search::corpus::SearchReader;
use crate::search::corpus::SearchWriter;

use super::node_catalog::NodeCatalog;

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

/// A catalog of `nodes`, row ids 1, 2, ... in list order.
pub(super) fn catalog(nodes: &[Node]) -> NodeCatalog {
    let rows = catalog_rows(nodes);
    let vocab = super::build_live_name_segments::build_live_name_segments(&rows);
    NodeCatalog::from_rows(rows, vocab, Some(1))
}

/// A catalog with precisely the supplied vocabulary, including stale names.
pub(super) fn catalog_with_vocab(nodes: &[Node], vocab: &[(&str, &str)]) -> NodeCatalog {
    let mut pairs = vocab.to_vec();
    pairs.sort_unstable();
    let mut segments: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
    for (segment, name) in pairs {
        segments.entry(segment.into()).or_default().push(name.into());
    }
    NodeCatalog::from_rows(catalog_rows(nodes), segments, Some(1))
}

pub(super) fn nodes_of(nodes: &[Node], ids: &[&str]) -> Result<Vec<Node>, String> {
    Ok(nodes.iter().filter(|node| ids.contains(&node.id.as_str())).cloned().collect())
}

fn catalog_rows(nodes: &[Node]) -> Vec<CatalogNode> {
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| CatalogNode {
            row_id: i as i64 + 1,
            id: n.id.clone(),
            name: n.name.clone(),
            qualified_name: n.qualified_name.clone(),
            kind: n.kind,
            language: n.language,
            file_path: n.file_path.clone(),
        })
        .collect()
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
        store.fill_search_counts().expect("fill search counts");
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

    /// Write `nodes` (one file's) to the index through a new writer.
    pub(super) fn write_more(&self, nodes: &[Node]) {
        let store = Store::open_writer(&self.dir.join(DATABASE_FILENAME)).expect("open the writer");
        write(&store, nodes);
        store.close().expect("close the writer");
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
