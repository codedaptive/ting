use ::shared::test_support::TempDir;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use search_catalog::NodeCatalog;
use store::{Store, StoreBatch};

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

/// Populate all lookups through the same store and revision check used by live searches.
pub(super) fn catalog(nodes: &[Node]) -> NodeCatalog {
    let dir = TempDir::new("catalog");
    let store = Store::open_writer(&dir.join("ccting.db")).unwrap();
    store
        .write_batch(&StoreBatch {
            nodes,
            edges: &[],
            references: &[],
            files: &[],
        })
        .unwrap();
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&store).unwrap();
    store.close().unwrap();
    catalog
}
